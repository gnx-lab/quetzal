# SDK de Go para Quetzal

Cliente de la API HTTP de `gnxbox`, sin dependencias externas de Go. No requiere `gnxbox access` ni el daemon de Fungi.

```go
import "github.com/mayas-alas/quetzal/sdk/go"
```

El paquete se llama `gnxbox`. Si usabas `github.com/mayas-alas/quetzal/go/gnxbox`, sustituye la importación por la anterior y ejecuta `go mod tidy`. Elige una revisión que incluya `sdk/go`.

Ejecuta `go test ./...` desde este directorio.
