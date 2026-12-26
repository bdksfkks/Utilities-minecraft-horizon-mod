# Horizon Utilities

Mod nativo para **Starling** (Minecraft: Java Edition 26.3 en Android, motor **Sunrise**, derivado de Horizon), inspirado en los add-ons
de utilidades de Bedrock: **sin comandos**. Todo funciona con acciones normales del juego, sin trucos.

## Funciones

| Función | Cómo se usa |
|---|---|
| **Picar vetas** | Agachado, rompe un mineral con un pico: cae toda la veta (máx. 64; las variantes de pizarra profunda cuentan como la misma veta) |
| **Talar árboles** | Agachado, rompe un tronco con un hacha: cae todo el árbol (máx. 128; también tallos del Nether) |
| **Replantado automático** | Al cosechar trigo, zanahorias, patatas, remolachas o verrugas maduras, se replantan solas (gasta una semilla de lo que sueltan) |
| **Punto de muerte** | Un haz rojo marca dónde moriste por última vez |
| **Buscador** | Ver abajo |
| **X-Ray** | Botón en el menú del Buscador, interruptor en *Settings* o **F4** con teclado |
| **Cámara libre** | Botón en el menú del Buscador o **F6**: la cámara vuela sola (muévete, salta para subir, agáchate para bajar); el jugador se queda quieto |
| **Durabilidad** | Usos restantes de lo que llevas en las manos, junto a la barra de objetos, y aviso al quedar un 10 % |
| **Brillo máximo** | Visión nocturna sin partículas mientras esté activado (apagado por defecto) |
| **FPS dinámicos** | 10 FPS cuando el juego no está en primer plano y 1 minimizado: ahorra batería |
| **Puentes rápidos** | Agachado, con un bloque en la mano, clic derecho al aire: pone el bloque bajo tus pies o en el borde de delante |

Las roturas en cadena cuentan como hechas por el jugador: respetan la herramienta, Fortuna/Toque de seda,
gastan durabilidad y se paran si la herramienta se rompe.

### Buscador

Crafteo sin forma: **1 lingote de hierro + 1 polvo de redstone**.

- **Usar (clic derecho / tocar)**: abre el **menú del Buscador** con un botón por objetivo: diamante, hierro,
  oro, esmeralda, redstone, lapislázuli, cobre, carbón, cuarzo, escombros ancestrales, cofres/barriles,
  generadores de mobs y **cofres con un objeto** (élitros, diamantes, manzana de oro encantada, tótem,
  plantilla y lingote de netherite, libro encantado, silla de montar y esmeraldas). Al elegir, busca el más
  cercano (48 bloques a la redonda) y dibuja una **línea guía** hasta él a través de las paredes.
- **Agachado + usar**: repite la última búsqueda.
- El menú también tiene un botón para **activar o desactivar el X-Ray**.
- Funciona en todas las dimensiones (Overworld, Nether, End).
- **Cofres con un objeto**: el servidor revisa cofres, barriles y cajas de shulker, y también **marcos de objetos**
  (los élitros de las naves del End están en uno), en la zona cargada (12 chunks a la redonda). Te dice cuántos hay
  y la línea te guía al más cercano. Como hace un embudo, revisar un cofre de estructura sin abrir genera su botín.
- Funciona en todas las dimensiones (Overworld, Nether, End).
- Al minar o romper el objetivo te avisa; clic derecho de nuevo busca el siguiente.

### X-Ray (F4)

- La piedra, pizarra, tierra, grava, netherrack, piedra del End, etc. se vuelven **transparentes**.
- Solo la piedra **expuesta** (la que da a una cueva, al aire o al agua) lleva un **borde blanco** en un radio de
  10 bloques, para que reconozcas el suelo, las paredes y por dónde caminas.
- Los minerales en 24 bloques a la redonda llevan un contorno de color, visible a través de las paredes.

Es solo de cliente: las colisiones no cambian y no afecta al resto del mod. ⚠️ En la mayoría de servidores multijugador se considera trampa.

## Ajustes

En *Opciones > Mods > Horizon Utilities > Settings* puedes activar o desactivar cada función:
X-Ray, picar vetas, talar árboles, replantado, marca del punto de muerte, brillo máximo,
durabilidad, FPS dinámicos y puentes rápidos.

## Instalar en Starling (Android)

1. Abre `horizon_utilities.smod` con Starling (o cópialo a la carpeta de mods de `Starling`).
2. *Opciones > Mods > **Compile***: Starling compila el mod en su servicio para tu versión y reinicia.

## Instalar en Horizon (PC)

1. Copia `horizon_utilities.hmod` a la carpeta de mods de Horizon (o ábrelo con el launcher).
2. El launcher lo compila para tu versión. Hecho para Horizon 26.4.1 (Nightly `0342a42`); es
   *portable*: sigue funcionando en Nightlies posteriores mientras no cambie la API que usa.

En PC el X-Ray se activa con **F4** (cambiable en *Controles*), además del menú del Buscador y *Settings*.

## Compilar (desarrollo)

Fijado al SDK de Sunrise `814d486` (el mismo que Sunny Ultimine); el código también se comprobó contra
la API de Starling v0.9.2.

```sh
cargo install --locked --git https://github.com/starling-client/starling cargo-sunrise-mod
cargo sunrise-mod build           # → target/sunrise-mod/horizon_utilities.smod
cargo sunrise-mod check
```

### Versión de Horizon (PC): carpeta `horizon/`

El código es el mismo para los dos motores. Lo que cambia entre APIs está solo en `compat.rs`
(`src/compat.rs` para Starling, `horizon/src/compat.rs` para Horizon) y en `lib.rs`. Tras tocar el
código común en `src/`, cópialo a la versión de PC:

```sh
./horizon/sync.sh
cd horizon
cargo horizon-mod build           # → horizon/target/horizon-mod/horizon_utilities.hmod
cargo horizon-mod check
```

## Estructura

```
src/lib.rs      hooks del juego; reparte a cada módulo
src/compat.rs   lo que cambia entre motores (Starling / Horizon)
src/mining.rs   vetas, árboles y replantado (servidor)
src/finder.rs   Buscador (cliente)
src/chest_search.rs  búsqueda en cofres y marcos (servidor) y red
src/xray.rs     X-Ray (cliente)
src/death.rs    marca del punto de muerte (cliente)
src/extras.rs   cámara libre, durabilidad, FPS dinámicos, brillo y puentes rápidos
src/config.rs   radios, límites, colores, objetivos
src/settings.rs interruptores de cada función (pantalla Settings)
data/, assets/  objeto Buscador, receta y traducciones
horizon/        versión para Horizon de PC (mismo código, ver arriba)
```

Plan: ver `TODO.md`.
