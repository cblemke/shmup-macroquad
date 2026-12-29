# Añadir tu propio arte

Copia los PNG que quieras usar en [`assets/`](../assets/) y ejecuta `cargo +stable run --locked` desde la carpeta que contiene `Cargo.toml`. No hace falta añadirlos todos: sin imágenes, el juego sigue usando el fondo de estrellas y la nave de triángulos. Las imágenes se cargan al arrancar, así que reinicia el juego después de cambiarlas.

| Archivo | Qué preparar | Dónde ajustar el dibujo |
|---|---|---|
| `assets/fondo.png` | Una imagen vertical. Usa 540 × 760 px (o la misma proporción) para que no se deforme. | `background` en [`view.rs`](../src/view.rs) lo dibuja antes que las naves y el HUD. |
| `assets/nave.png` | Un PNG transparente, centrado y con la proa hacia arriba. | `player_ship` en [`view.rs`](../src/view.rs) lo centra en la posición de la nave y lo ajusta a un máximo de 36 px en partida. El tamaño visual no cambia las colisiones. |
| `assets/nave-animada.png` | Una sola fila de cuatro fotogramas del mismo tamaño, sin separación. Por ejemplo, cuatro celdas de 32 × 32 px en un PNG de 128 × 32 px. | Cambia `SHIP_FRAMES` en [`art.rs`](../src/art.rs) si usas otro número y `SHIP_FRAME_RATE` en [`view.rs`](../src/view.rs) para ajustar la velocidad. |
| `assets/retrato.png` | Un retrato, preferiblemente cuadrado. | Al llegar al taller, `shop` en [`view.rs`](../src/view.rs) muestra el retrato, el nombre y una línea de diálogo. |

[`art.rs`](../src/art.rs) contiene las rutas y carga las texturas una sola vez. Si están las dos imágenes de la nave, se usa la animada; si su ancho no se puede dividir en fotogramas iguales, se intenta cargar la estática. `player_ship` calcula qué fotograma toca y lo pasa a `DrawTextureParams::source`: Macroquad dibuja solo ese recorte, no la hoja entera. Para probar una animación de seis fotogramas a doce por segundo, cambia `SHIP_FRAMES` a `6` y `SHIP_FRAME_RATE` a `12.0`.

Para cambiar el diálogo, prueba a sustituir el bloque del retrato al principio de `shop` por este:

```rust
if let Some(portrait) = portrait {
    let line = if game.profile.credits == 0 {
        "No quedan monedas. Puedes continuar sin comprar."
    } else {
        "Revisa las mejoras antes de salir."
    };
    draw_dialogue(portrait, "Ada", line);
}
```

El ejemplo elige la frase según el saldo. Si quieres una conversación con varias intervenciones, guarda un índice de diálogo en [`game.rs`](../src/game.rs), avánzalo al confirmar en [`menus.rs`](../src/game/menus.rs) y usa ese índice para decidir qué frase dibujar. La vista solo muestra la línea; la lógica del juego decide cuándo cambia.

## Cambiar un enemigo o un jefe

1. Empieza por cambiar el color o la silueta de `EnemyKind::Fragile` en el bucle de enemigos de `flight` en [`view.rs`](../src/view.rs). Es una nave pequeña que sale a menudo en los primeros sectores.
2. Si prefieres usar un PNG, añade una ruta y un campo opcional a `Art` en [`art.rs`](../src/art.rs) y cárgalo una sola vez en `Art::load`. En el dibujo, llama a `draw_sprite` con el rectángulo de la imagen completa y la posición del enemigo. Si falta la imagen, conserva el dibujo geométrico.
3. Para un jefe, busca `boss_ship` en [`view.rs`](../src/view.rs). En el sector 9, `colossus_interior` dibuja el casco sobre el fondo habitual; en ese combate no se muestra `fondo.png`.

Primero cambia el arte, no el radio de colisión. Prueba los impactos y los avisos de ataque: una silueta nueva puede hacer que una colisión correcta parezca injusta si el dibujo no coincide con lo que el jugador espera.

[Volver al README](../README.md#guías-de-personalización)
