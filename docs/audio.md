# Cambiar la música y los efectos

Órbita reproduce una pista durante el vuelo y otra durante los jefes. Cada una tiene una intro que suena una vez y un tramo que se repite. La fanfarria de fin de sector y la música de créditos se reproducen una sola vez. Los archivos se leen desde [`src/sound/`](../src/sound/) al compilar: no hace falta copiarlos junto al ejecutable.

## Sustituir una pista

1. Exporta dos archivos **OGG Vorbis**, uno para la intro y otro para el bucle. Usa la misma frecuencia de muestreo y número de canales en ambos. Para el bucle, corta justo donde quieres volver al comienzo, sin añadir silencio al final ni fundidos automáticos.
2. Sustituye el par correspondiente de [`src/sound/`](../src/sound/) o cambia las dos rutas en `Track::flight` o `Track::boss` dentro de [`src/audio.rs`](../src/audio.rs). Las rutas de `include_bytes!` son relativas a ese archivo Rust.

   | Pista | Intro actual | Bucle actual |
   |---|---|---|
   | Vuelo | `Warp to the Unknown Intro.ogg` | `Warp to the Unknown Loop.ogg` |
   | Jefe | `BossFightIntro.ogg` | `BossFightLoop.ogg` |

3. Ejecuta `cargo +stable test --locked audio::tests::supplied_intros_and_loops_decode_at_matching_rates`. La prueba verifica que los pares se decodifican, duran más de cero y coinciden en frecuencia y canales. Luego ejecuta `cargo +stable run --locked`, escucha el salto de la intro al bucle y deja que el bucle dé al menos dos vueltas. La prueba no detecta clics, silencios ni diferencias de volumen.
4. Si distribuyes el juego, genera un ejecutable nuevo: el anterior seguirá llevando las pistas con las que se compiló. Usa música que puedas redistribuir con tu versión del juego.

## Cambiar la fanfarria o la música de créditos

Exporta un único OGG Vorbis por pista y sustituye `LevelComplete.ogg` o `The Final Credits.ogg` en [`src/sound/`](../src/sound/). Si cambias los nombres, actualiza las rutas en `Theme::one_shot`, en [`src/audio.rs`](../src/audio.rs). Los OGG actuales se han convertido a partir de los MP3 originales, que el juego no necesita al ejecutarse.

La fanfarria empieza en cuanto cae el jefe y no se reinicia al pasar de la recogida al taller. Si te quedas en el taller después de que termine, no se repite. Si despegas antes, la música de vuelo la sustituye. Tras el último jefe, la música de créditos empieza cuando termina la recogida de monedas. Puedes dejar que suene entera o volver al título.

## Ajustar la mezcla

- En `Audio::update`, `sink.set_volume(0.38)` controla la música. Baja ese valor si tapa los efectos.
- Los efectos de disparo y explosión actuales se sintetizan en `Audio::new` y `explosion`. Sus niveles se ajustan por separado con `amplify(0.14)` y `amplify(0.33)` en `Audio::update`.
- La pausa detiene la música y al salir de ella continúa la misma pista. Al perder la última vida se corta la música para dejar sonar la explosión sin acompañamiento.

[Volver al README](../README.md#guías-de-personalización)
