# Shmup en Rust y Macroquad

Este proyecto nació como un ejercicio para aprender Rust y [Macroquad](https://macroquad.rs/) haciendo un juego de naves de desplazamiento vertical. La idea es que también sirva como punto de partida para tu propio juego: puedes empezar cambiando una oleada o un disparo sin tener que montar la ventana y los controles desde cero. Órbita dibuja las naves, las balas y las explosiones con figuras geométricas de serie, y puedes sustituir parte de ese arte por tus propias imágenes.

Empiezas con **tres vidas** y un disparo recto. Esquiva las balas moradas y recoge los puntos que dejan los enemigos al caer. Algunos también sueltan mejoras: **Cadencia** dispara más rápido, **Cañón doble** añade dos disparos rectos laterales y **Apertura** añade dos disparos diagonales. Los escudos absorben un impacto por carga. Tras derrotar al primer jefe, puedes gastar puntos en el taller antes de salir hacia el segundo sector.

![Partida en el primer sector: la nave dispara entre varios enemigos, balas moradas y una mejora de cadencia.](docs/orbita.png)

## Descargar y jugar

En **Windows de 64 bits**, puedes descargar el [ZIP de Órbita para Windows](https://github.com/cblemke/shmup-macroquad/releases/latest/download/orbita-windows-x64.zip), extraerlo y abrir `shmup.exe` sin instalar Rust. Si habías descargado la versión 0.1.0 y no se abría, descarga la 0.1.1 o una posterior.

### Ejecutar desde el código fuente

Necesitas [Rust estable y Cargo](https://www.rust-lang.org/tools/install) y un entorno gráfico de escritorio. En Debian o Ubuntu, instala las dependencias nativas si no las tienes:

```bash
sudo apt install build-essential pkg-config libudev-dev libx11-dev libxi-dev libgl1-mesa-dev
```

Descarga el código y ejecútalo:

```bash
git clone https://github.com/cblemke/shmup-macroquad.git
cd shmup-macroquad
cargo +stable run --locked
```

También puedes descargar el ZIP desde **Code → Download ZIP** en GitHub. Descomprímelo y ejecuta el último comando desde la carpeta que contiene `Cargo.toml`. Para compilar con optimizaciones, usa `cargo +stable build --release --locked`.

| Acción | Teclado | Mando |
|---|---|---|
| Mover la nave | WASD o flechas | Stick izquierdo o cruceta |
| Disparar | Espacio | A, RB o RT |
| Pausar | Esc o P | Start |
| Elegir en el taller | Arriba/abajo o W/S | Stick izquierdo o cruceta |
| Confirmar | Intro o Espacio | A |

Los nombres de botones del mando siguen la disposición de Xbox.

Si juegas en **WSL** y el título no detecta el mando, abre la versión nativa de Windows con el mando conectado al equipo. La ventana de Linux puede abrirse en Windows, pero eso no implica que WSL reciba el dispositivo. Para compilar la versión nativa tú mismo, ejecuta `cargo +stable run --locked` con Rust para Windows desde PowerShell, no desde WSL.

## Cómo funciona

1. [`src/main.rs`](src/main.rs) abre la ventana y ejecuta el bucle: leer controles, actualizar el juego, dibujar y ceder el turno a Macroquad con `next_frame().await`. El tiempo transcurrido entre fotogramas determina cuánto se mueven los objetos.
2. [`src/input.rs`](src/input.rs) convierte los eventos de teclado y de [Gilrs](https://docs.rs/gilrs/) en las mismas acciones. La lógica del juego no tiene que saber de qué dispositivo vienen.
3. [`src/game.rs`](src/game.rs) decide qué pasa: oleadas, disparos, impactos, recompensas, compras y cambios de pantalla. Por ejemplo, para detectar un impacto también se comprueba el tramo que recorrió la bala durante el fotograma, no solo su posición final.
4. [`src/view.rs`](src/view.rs) dibuja el estado actual. La nave se forma con triángulos, los impactos en enemigos se marcan en rojo y el HUD muestra vidas, escudos, mejoras y puntos disponibles.

## Añadir tu propio arte

Copia los PNG que quieras usar en [`assets/`](assets/) y ejecuta `cargo +stable run --locked` desde la carpeta que contiene `Cargo.toml`. No hace falta añadirlos todos: sin imágenes, el juego sigue usando el fondo de estrellas y la nave de triángulos. Las imágenes se cargan al arrancar, así que reinicia el juego después de cambiarlas.

| Archivo | Qué preparar | Dónde ajustar el dibujo |
|---|---|---|
| `assets/fondo.png` | Una imagen vertical. Usa 540 × 760 px (o la misma proporción) para que no se deforme. | `background` en [`view.rs`](src/view.rs) lo dibuja antes que las naves y el HUD. |
| `assets/nave.png` | Un PNG transparente, centrado y con la proa hacia arriba. | `player_ship` en [`view.rs`](src/view.rs) lo centra en la posición de la nave y lo ajusta a un máximo de 36 px en partida. El tamaño visual no cambia las colisiones. |
| `assets/nave-animada.png` | Una sola fila de cuatro fotogramas del mismo tamaño, sin separación. Por ejemplo, cuatro celdas de 32 × 32 px en un PNG de 128 × 32 px. | Cambia `SHIP_FRAMES` en [`art.rs`](src/art.rs) si usas otro número y `SHIP_FRAME_RATE` en [`view.rs`](src/view.rs) para ajustar la velocidad. |
| `assets/retrato.png` | Un retrato, preferiblemente cuadrado. | Al llegar al taller entre los dos niveles, `shop` en [`view.rs`](src/view.rs) muestra el retrato, el nombre y una línea de diálogo. |

[`art.rs`](src/art.rs) contiene las rutas y carga las texturas una sola vez. Si están las dos imágenes de la nave, se usa la animada; si su ancho no se puede dividir en fotogramas iguales, se intenta cargar la estática. `player_ship` calcula qué fotograma toca y lo pasa a `DrawTextureParams::source`: Macroquad dibuja solo ese recorte, no la hoja entera. Para probar una animación de seis fotogramas a doce por segundo, cambia `SHIP_FRAMES` a `6` y `SHIP_FRAME_RATE` a `12.0`.

Para cambiar el diálogo, prueba a sustituir el bloque del retrato al principio de `shop` por este:

```rust
if let Some(portrait) = portrait {
    let line = if game.credits == 0 {
        "No quedan puntos. Puedes continuar sin comprar."
    } else {
        "Revisa las mejoras antes de salir."
    };
    draw_dialogue(portrait, "Ada", line);
}
```

El ejemplo elige la frase según los puntos. Si quieres una conversación con varias intervenciones, guarda un índice de diálogo en [`game.rs`](src/game.rs), avánzalo al confirmar y usa ese índice para decidir qué frase dibujar. La vista solo muestra la línea; la lógica del juego decide cuándo cambia.

## Ideas para ampliarlo

- **Ajustar la dificultad.** Experimenta con la cadencia en `fire`, el ritmo de las oleadas en `update_wave` o los precios en `Upgrade::price`, dentro de [`game.rs`](src/game.rs).
- **Añadir un tercer sector.** Extrae las oleadas, las estadísticas del jefe y el nombre de cada sector a una configuración común. Así podrás añadir niveles sin repartir casos especiales entre la lógica y la interfaz.
- **Crear enemigos y jefes con personalidad.** Prueba formaciones, ataques que se anuncien antes de salir o un segundo patrón que se active cuando el jefe pierde la mitad de la vida.
- **Personalizar el juego.** Empieza por sustituir una de las naves geométricas por un sprite, añadir efectos de sonido o permitir reasignar teclas y botones.

Después de un cambio, puedes verificar el formato, ejecutar las pruebas y revisar el código con Clippy:

```bash
cargo +stable fmt --check
cargo +stable test --locked
cargo +stable clippy --locked --all-targets -- -D warnings
```

## Licencia

El proyecto se publica bajo la [licencia Apache 2.0](LICENSE).
