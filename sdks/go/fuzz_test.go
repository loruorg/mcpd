package mcpd

import "testing"

// The header comes from whoever called the service that runs this SDK. Any
// bytes must be read without a panic, and a header that is accepted must be
// one this package writes the same way for the next service.
func FuzzParseTraceparent(f *testing.F) {
	for _, seed := range []string{
		"",
		"00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
		"01-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01-cc",
		"  00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-ff\t",
		"ff-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
		"00-00000000000000000000000000000000-0000000000000000-00",
		"----",
	} {
		f.Add(seed)
	}
	f.Fuzz(func(t *testing.T, header string) {
		parsed, ok := ParseTraceparent(header)
		if !ok {
			if parsed != (TraceContext{}) {
				t.Fatalf("a refused header left %+v behind", parsed)
			}
			return
		}
		if !parsed.Valid() {
			t.Fatalf("%q was accepted with identifiers that are not valid: %+v", header, parsed)
		}
		again, ok := ParseTraceparent(parsed.Traceparent())
		if !ok || again != parsed {
			t.Fatalf("%q was read as %+v, written as %q and read back as %+v", header, parsed, parsed.Traceparent(), again)
		}
	})
}
