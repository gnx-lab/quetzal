# SDK de Go para Quetzal

Cliente de la API HTTP de Runtime, sin dependencias externas de Go. Permite consultar y operar sesiones desde tu programa. No requiere el cliente de acceso privado y no aplica la política de salida por su cuenta.

## Añadir a un proyecto

Requiere Go 1.22 o posterior, acceso a un [anfitrión Quetzal](../../apps/runtime/README.md) y un token de administración. Desde tu módulo, añade la dependencia y fija el commit que vas a usar:

```sh
go get github.com/mayas-alas/quetzal/sdk/go@main
```

Sustituye `main` por un SHA revisado para fijar la versión. El paquete se llama `gnxbox`. Si migras desde `github.com/mayas-alas/quetzal/go/gnxbox`, cambia el import y ejecuta `go mod tidy`.

## Consultar sesiones

Configura `GNXBOX_URL` con la dirección del panel y `GNXBOX_API_TOKEN` en el entorno, sin guardarlo en el código. Usa HTTPS o un túnel de confianza si el cliente no está en el mismo equipo.

```go
package main

import (
    "context"
    "fmt"
    "log"
    "os"

    "github.com/mayas-alas/quetzal/sdk/go"
)

func main() {
    url, token := os.Getenv("GNXBOX_URL"), os.Getenv("GNXBOX_API_TOKEN")
    if url == "" || token == "" {
        log.Fatal("configura GNXBOX_URL y GNXBOX_API_TOKEN")
    }
    client := gnxbox.New(url, token)
    sessions, err := client.ListSessions(context.Background())
    if err != nil {
        log.Fatal(err)
    }
    for _, session := range sessions {
        fmt.Println(session.Name)
    }
}
```

Para comprobar el SDK, ejecuta `go test ./...` desde este directorio. Para conocer los límites de la API y el visor, consulta la [guía de Runtime](../../apps/runtime/README.md#automatizar-y-revisar).
