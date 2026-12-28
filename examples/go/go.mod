module github.com/loruorg/mcpd/examples/go

go 1.21

require github.com/loruorg/mcpd/sdks/go v0.0.0

// The SDK lives in this repository, so the example builds against the working
// tree rather than a published version.
replace github.com/loruorg/mcpd/sdks/go => ../../sdks/go
