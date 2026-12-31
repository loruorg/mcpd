"""Which key a request carries (contract section 2.0.1)."""

from __future__ import annotations

from typing import Callable, Dict, Mapping, Optional

from ._generated import KEY_ROUTES

#: The scopes that can have a key of their own, and the variable of each.
#: `ingest` is the API key's.
VARIABLES = {
    "read": "MCPD_READ_KEY",
    "write": "MCPD_WRITE_KEY",
    "execute": "MCPD_EXECUTE_KEY",
    "worker": "MCPD_WORKER_KEY",
}


def scoped_keys(
    api_key: Optional[str],
    given: Mapping[str, Optional[str]],
    env: Callable[[str], Optional[str]],
) -> Dict[str, str]:
    """The key for each scope that has its own.

    A key given in code beats the environment, but an API key equal to its own
    variable came from there: `api_key=os.environ["MCPD_API_KEY"]` must not hide
    `MCPD_READ_KEY`, which `mcpd signup` writes beside it.
    """
    in_code = None if api_key == env("MCPD_API_KEY") else api_key
    keys = {scope: given.get(scope) or in_code or env(name) for scope, name in VARIABLES.items()}
    return {scope: key for scope, key in keys.items() if key}


def scope_of(method: str, path: str) -> Optional[str]:
    """The scope a request needs, or `None` for one outside the generated table."""
    if method == "GET":
        return "read"
    parts = path.split("?", 1)[0].split("/")
    for route_method, template, scope in KEY_ROUTES:
        wanted = template.split("/")
        if (route_method == method and len(wanted) == len(parts)
                and all(w.startswith("{") or w == p for w, p in zip(wanted, parts))):
            return scope
    return None
