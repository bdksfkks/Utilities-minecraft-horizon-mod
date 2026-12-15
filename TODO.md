# Pendiente

Estado: el código pasa `cargo check` contra `horizon-mod-api` (horizon-rust/horizon, dic. 2026). Falta probarlo en el juego.

## Fase 1 (hecha, por probar en el juego)
- [ ] Fijar la build: `cargo horizon-mod update` y probar en el juego.
- [ ] Revisar el modelo y la textura del Buscador (ahora usa el de la brújula de recuperación).

## Buscador: buscar contenido de cofres (p. ej. élitros)
El cliente no conoce lo que hay dentro de los cofres (el servidor solo lo envía al abrirlos), así que hace falta:
1. Un menú para elegir qué buscar (pantalla propia o el objeto de la otra mano como filtro).
2. Que el servidor revise los contenedores y los marcos (los élitros del End están en un marco de objetos).
3. Enviar el resultado al cliente por red (payloads) para dibujar la línea.
No encontré en la API una lectura directa del inventario de un cofre en el servidor: investigar las capabilities.
Solo se puede revisar lo que está cargado; el mapa sin generar no se puede analizar.

## Fase 2: control universal (objeto con menú)
Hora, clima, ir al punto de muerte, casa y spawn.

## Fase 3: objetos portátiles
Mesa de crafteo, cofre de ender, horno, bolsas de almacenamiento y de XP, casco de minero.

## Fase 4: interfaz
Información de comida en la barra de acción, barras de vida e indicadores de daño de los mobs.

## Otros
- [ ] Ajustes en pantalla para activar o desactivar cada función (`how-to/mod-settings.md`).
- [ ] Replantado en dimensiones de otros mods.
