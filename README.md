# Horizon Utilities

Mod nativo para **Horizon** (Minecraft: Java Edition 26.3 reescrito en Rust). Añade utilidades estilo
*Essentials* para ahorrar tiempo y un **X-Ray integrado** que se activa con **F4** sin desactivar nada más.

## Comandos

| Comando | Qué hace | Permiso |
|---|---|---|
| `/sethome [nombre]` | Guarda un home (por defecto `casa`, máx. 5) | todos |
| `/home [nombre]` | Te teletransporta a tu home | todos |
| `/delhome <nombre>` · `/homes` | Borra / lista tus homes | todos |
| `/back` | Vuelve a donde estabas antes del último teletransporte del mod | todos |
| `/spawn` | Va al spawn fijado con `/setspawn` | todos |
| `/tpa <jugador>` · `/tpaccept` · `/tpdeny` | Solicitudes de teletransporte (caducan a los 60 s) | todos |
| `/setspawn` | Fija el spawn del mod en tu posición | op (2) |
| `/heal` · `/feed` | Cura / sacia el hambre | op (2) |
| `/day` · `/night` · `/sun` | Hora del día / despejar el clima | op (2) |

Los homes y el spawn se guardan dentro de la partida (`horizon-mod-data/horizon_utilities/homes.txt`).

## X-Ray (F4)

- **F4** activa/desactiva el X-Ray (cambiable en *Opciones > Controles*). Aparece un aviso en la barra de acción.
- Marca con contornos de colores, a través de las paredes, los minerales en un radio de 24 bloques
  (carbón, hierro, cobre, oro, redstone, lapislázuli, diamante, esmeralda, cuarzo, escombros ancestrales).
- Es solo de cliente: no cambia el mundo ni afecta a los comandos.
- ⚠️ En la mayoría de servidores multijugador el X-Ray se considera trampa. Úsalo en un solo jugador o donde esté permitido.

## Compilar y probar

Requiere Rust 1.95+ y la herramienta de mods de Horizon:

```sh
cargo install --locked --git https://github.com/horizon-rust/horizon cargo-horizon-mod
cargo horizon-mod update          # fija la build de Horizon en horizon-mod.toml ([native])
cargo horizon-mod build           # genera target/horizon-mod/horizon_utilities.hmod
cargo horizon-mod run -- --resources /ruta/a/resources
```

Instala el `.hmod` en la carpeta de mods de tu instancia (el launcher lo compila para tu build).

## Estructura

```
horizon-mod.toml   manifiesto del mod
src/lib.rs         hooks del juego; reparte a cada módulo
src/commands.rs    comandos (servidor)
src/xray.rs        X-Ray (cliente)
src/config.rs      ajustes: radio, colores, límites
assets/            traducciones (es_es, en_us)
```

## Ideas siguientes

VeinMiner y talar árboles enteros (agachado), `/kit`, `/repair`, `/warp`, replantado automático,
ordenar inventario, ajustes en pantalla. Ver `TODO.md`.
