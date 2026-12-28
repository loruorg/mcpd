"""What a body says while it runs, sent beside it.

`push` returns at once. What was pushed goes to the daemon in order, a batch at
a time, on a thread of its own, and what cannot be sent is tried again until the
step ends. The body never hears about any of it: this is for whoever is
watching, and the step's output is what the run goes on with.
"""

from __future__ import annotations

import json
import threading
from typing import Any, Callable, List, Optional

from ._generated import DeltaAck
from .transport import McpdError, encode

#: How long the first item of a batch waits for others, in seconds.
GATHER = 0.1
#: How long a batch that could not be sent waits, in seconds.
AGAIN = 1.0
#: How long the end of a step waits for the last of it to be sent, in seconds.
FLUSH = 5.0
#: The most items one call takes.
BATCH = 500
#: The most items kept while the daemon cannot be reached.
HELD = 10_000
#: Text is joined to the text before it up to this many characters.
JOINED = 8_192


class OutputSender:
    """Sends one attempt's live output. See the module comment."""

    def __init__(self, send: Callable[[int, List[Any]], DeltaAck]) -> None:
        self._send = send
        self._lock = threading.Lock()
        self._held: List[Any] = []
        # Whether text may join the newest item. Not once it was sent: the
        # daemon may have it.
        self._open = False
        self._index = 0
        self._stopped = False
        self._finishing = threading.Event()
        self._pushed = threading.Event()
        self._thread: Optional[threading.Thread] = None

    def push(self, item: Any) -> None:
        """Hold `item` to be sent. Raises when it cannot be written as JSON."""
        if not isinstance(item, str):
            # As it is now: the body may change what it handed over.
            item = json.loads(json.dumps(encode(item)))
        with self._lock:
            if self._finishing.is_set():
                return
            last = self._held[-1] if self._held and self._open else None
            if isinstance(item, str) and isinstance(last, str) and len(last) + len(item) <= JOINED:
                self._held[-1] = last + item
            elif len(self._held) < HELD:
                self._held.append(item)
                self._open = True
            if self._thread is None:
                self._thread = threading.Thread(target=self._run, name="mcpd-output", daemon=True)
                self._thread.start()
        self._pushed.set()

    def finish(self) -> None:
        """Send what is left, once, and take nothing more."""
        with self._lock:
            self._finishing.set()
        self._pushed.set()
        if self._thread is not None:
            self._thread.join(FLUSH)
        self.stop()

    def stop(self) -> None:
        """Take nothing more and send nothing more."""
        with self._lock:
            self._stopped = True
            self._held = []
        self._finishing.set()
        self._pushed.set()

    def _run(self) -> None:
        wait = GATHER
        while True:
            self._pushed.wait()
            self._pushed.clear()
            last = self._finishing.wait(wait)
            sent = self._drain()
            if last or self._stopped:
                return
            wait = GATHER if sent else AGAIN
            if not sent:
                self._pushed.set()

    def _drain(self) -> bool:
        """Send what is held. False when some of it has to be tried again."""
        while True:
            with self._lock:
                if self._stopped or not self._held:
                    return True
                items, self._held = self._held[:BATCH], self._held[BATCH:]
            try:
                full = self._send(self._index, items).full
            except McpdError as exc:
                if not getattr(exc, "retryable", False):
                    # An answer that will not change: the lease is lost, or
                    # this daemon does not take the call.
                    self.stop()
                    return True
                with self._lock:
                    if not self._stopped:
                        self._held = items + self._held
                        self._open = False
                return False
            self._index += len(items)
            if full:
                self.stop()
