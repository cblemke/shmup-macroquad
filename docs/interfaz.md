# Cambiar los textos y gráficos de la interfaz

El HUD muestra el estado durante la partida: vidas, arma, escudo temporal, blindaje y combustible. Se dibuja cada fotograma en `hud`, en [`src/view.rs`](../src/view.rs). El estado viene del juego; cambiar cómo se presenta no cambia las reglas.

## Cambiar «BLIND»

1. Busca `BLIND 1` en [`src/view.rs`](../src/view.rs).
2. Sustituye el primer argumento de esa llamada a `draw_text` por este, sin cambiar el resto:

   ```rust
   if player.armour { "BLINDAJE" } else { "SIN BLIND." },
   ```

3. Ejecuta `cargo +stable run --locked` desde la raíz. En modo libre, entra al taller, equipa blindaje y comprueba el texto antes y después de recibir un impacto. Si llevas escudo temporal, deja que caduque antes de probar el blindaje.

En `draw_text(texto, x, y, tamaño, color)`, `x` parte del borde izquierdo y `y` marca la línea base del texto. El origen de la pantalla está arriba a la izquierda. Si una etiqueta larga se come la siguiente, acórtala, reduce el tamaño o ajusta su posición. Para alinear según el ancho real, fíjate en cómo el saldo usa `measure_text`.

## Cambiar colores y barras

- Los colores de la interfaz están al principio de [`src/view.rs`](../src/view.rs). Si solo quieres recolorear el blindaje, cambia el color de su llamada a `draw_text`: cambiar `GOLD` afecta también a otros elementos que lo usan.
- La barra de combustible usa dos rectángulos superpuestos. El primero dibuja la pista y el segundo se llena con la fracción `player.fuel / game.profile.max_fuel()`. Si cambias su posición o ancho, ajusta los dos rectángulos.
- El título y el taller se dibujan en `title` y `shop`. Los nombres y descripciones de las mejoras vienen de `ShopUpgrade::label` y `description` en [`src/equipment.rs`](../src/equipment.rs); los mensajes de compra salen de `update_shop` en [`src/game/menus.rs`](../src/game/menus.rs).
- Si mueves un botón que responde a clics, revisa su rectángulo en [`src/game/menus.rs`](../src/game/menus.rs). Por ejemplo, `mode_button` se usa para dibujar las opciones de la pantalla de título y detectar el clic en el mismo sitio. Prueba también teclado y mando.

[Volver al README](../README.md#guías-de-personalización)
