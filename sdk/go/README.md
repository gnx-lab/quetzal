# Browser Host SDK for Go

Client for the `gnxbox` HTTP API. No third-party Go dependencies. It is independent of `quetzal-access` and Fungi.

```go
import "github.com/mayas-alas/quetzal/sdk/go"
```

The package name is `gnxbox`. If upgrading from the original tree, replace `github.com/mayas-alas/quetzal/go/gnxbox` with the new import and run `go mod tidy`. Use a revision that contains `sdk/go`; the old beta tag does not contain this module path.

Run `go test ./...` from this directory.
