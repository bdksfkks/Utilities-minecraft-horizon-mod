# Horizon Utilities

Mod nativo para **Horizon** (Minecraft: Java Edition 26.3 reescrito en Rust), inspirado en los add-ons
de utilidades de Bedrock: **sin comandos**. Todo funciona con acciones normales del juego, sin trucos.

## Funciones

| Función | Cómo se usa |
|---|---|
| **Picar vetas** | Agachado, rompe un mineral con un pico: cae toda la veta (máx. 64; las variantes de pizarra profunda cuentan como la misma veta) |
| **Talar árboles** | Agachado, rompe un tronco con un hacha: cae todo el árbol (máx. 128; también tallos del Nether) |
| **Replantado automático** | Al cosechar trigo, zanahorias, patatas, remolachas o verrugas maduras, se replantan solas (gasta una semilla de lo que sueltan) |
| **Punto de muerte** | Un haz rojo marca dónde moriste por última vez |
| **Buscador** | Ver abajo |
| **X-Ray** | **F4** lo activa o desactiva (cambiable en *Opciones > Controles*) |

Las roturas en cadena cuentan como hechas por el jugador: respetan la herramienta, Fortuna/Toque de seda,
gastan durabilidad y se paran si la herramienta se rompe.

### Buscador

Crafteo sin forma: **1 lingote de hierro + 1 polvo de redstone**.

- **Clic derecho**: busca el objetivo más cercano (48 bloques a la redonda, ±48 en altura) y dibuja una
  **línea guía** hasta él a través de las paredes. Muestra la distancia en la barra de acción.
- **Agachado + clic derecho**: cambia de objetivo: diamante, hierro, oro, esmeralda, redstone, lapislázuli,
  cobre, carbón, cuarzo, escombros ancestrales, cofres/barriles, generadores de mobs y **cofres con un objeto**:
  élitros, diamantes, manzana de oro encantada, tótem, plantilla y lingote de netherite, libro encantado,
  silla de montar y esmeraldas.
- **Cofres con un objeto**: el servidor revisa cofres, barriles y cajas de shulker, y también **marcos de objetos**
  (los élitros de las naves del End están en uno), en la zona cargada (12 chunks a la redonda). Te dice cuántos hay
  y la línea te guía al más cercano. Como hace un embudo, revisar un cofre de estructura sin abrir genera su botín.
- Funciona en todas las dimensiones (Overworld, Nether, End).
- Al minar o romper el objetivo te avisa; clic derecho de nuevo busca el siguiente.

### X-Ray (F4)

Marca con contornos de colores los minerales en 24 bloques a la redonda, a través de las paredes. Es solo de
cliente y no afecta al resto del mod. ⚠️ En la mayoría de servidores multijugador se considera trampa.

## Compilar y probar

Fijado a Horizon `7ec3f5b` (Minecraft 26.3, SDK publicado el 13 dic. 2026); compila y pasa `cargo horizon-mod check`.
Requiere Rust 1.95+ y la herramienta de mods de Horizon:

```sh
cargo install --locked --git https://github.com/horizon-rust/horizon cargo-horizon-mod
cargo horizon-mod build           # → target/horizon-mod/horizon_utilities.hmod
cargo horizon-mod run -- --resources /ruta/a/resources
```

Comparte e instala el `.hmod` (no la librería `.so`): el launcher de cada jugador lo compila para su build.
Para pasar a una build más nueva: `cargo horizon-mod update`.

## Estructura

```
src/lib.rs      hooks del juego; reparte a cada módulo
src/mining.rs   vetas, árboles y replantado (servidor)
src/finder.rs   Buscador (cliente)
src/chest_search.rs  búsqueda en cofres y marcos (servidor) y red
src/xray.rs     X-Ray (cliente)
src/death.rs    marca del punto de muerte (cliente)
src/config.rs   ajustes: radios, límites, colores, objetivos
data/, assets/  objeto Buscador, receta y traducciones
```

Plan: ver `TODO.md`.
