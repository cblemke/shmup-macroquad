# ¿Quieres ampliar Órbita? Empieza por aquí

No hace falta convertir la plantilla en un motor antes de empezar. Escoge una de estas ideas, haz que funcione en un sector y decide después qué merece separarse en otro módulo. El **modo libre** te ahorra recorrer la campaña en cada prueba.

| Si te apetece hacer… | Tu primera versión jugable |
|---|---|
| Un mecha que se transforma en tres naves | Cambia de forma en pleno vuelo con un botón. Cada forma se distingue al moverse o disparar. |
| Una novela visual entre niveles | Muestra una conversación corta al terminar un sector y una elección que cambie la siguiente escena. |
| Un shmup online cooperativo | Dos ventanas comparten una oleada corta: ambas ven las mismas naves y los mismos impactos. |

## Un mecha que se transforma en tres naves

**Empieza por:** añade una acción `transform` en [`src/input.rs`](../src/input.rs) que se active **al pulsar**, no mientras mantienes el botón. Guarda una forma —por ejemplo, **Caza → Artillero → Explorador**— en `Player`, en [`src/equipment.rs`](../src/equipment.rs). Deja que la lógica de vuelo cambie la forma y que la vista lea el resultado.

**Hazlo jugable:** primero cambia solo la silueta y una regla por forma. El Caza puede quedarse como está, el Artillero ganar apertura a cambio de velocidad y el Explorador moverse más rápido con un tiro recto. Toma `Player::travel` y `fire` en [`src/game/combat.rs`](../src/game/combat.rs) como puntos de entrada. Reutiliza una sola nave: cambiar de forma no debería rellenar combustible, devolver vidas ni borrar las mejoras.

**Después:** añade tres sprites o una animación de transformación siguiendo la [guía de gráficos](graficos.md). Prueba cambiar en mitad de una ráfaga y durante un impulso. Decide si la forma se conserva al morir antes de vincularla al guardado.

## Una novela visual entre sectores

**Empieza por:** añade una fase `Dialogue` en [`src/game.rs`](../src/game.rs), después de recoger las monedas de un jefe y antes de abrir el taller. Guarda el sector al que toca ir y el índice de la línea actual. Empieza con tres líneas fijas y deja que confirmar avance una sola línea.

**Hazlo jugable:** amplía `draw_dialogue` en [`src/view.rs`](../src/view.rs) para mostrar un retrato y texto largo en varias líneas. En la última línea, ofrece dos respuestas y guarda la elección en el estado del intento. Una conversación posterior puede leerla y mostrar una frase distinta. No hagas avanzar oleadas ni proceses compras mientras el diálogo tenga el control: un mismo botón no debería saltar texto y comprar equipo.

**Después:** lleva las escenas a un módulo propio cuando ya tengas una segunda conversación. Si quieres que una decisión sobreviva al cierre del juego, adapta [el guardado versionado](mejoras.md#1-guardar-el-rango-sin-romper-partidas-antiguas). Para empezar, mantener las elecciones solo durante el intento hace más fácil probar ambas ramas.

## Un shmup online cooperativo

**Empieza por:** antes de abrir una conexión, consigue que dos pilotos puedan jugar en el mismo sector en una sola ventana. [`src/game.rs`](../src/game.rs) hoy guarda un solo `player`; busca también qué asume un único jugador en el disparo, la recogida de objetos y el HUD. Para el prototipo, asigna un identificador a cada piloto y una regla simple para repartir monedas o vidas.

**Hazlo jugable:** prueba dos procesos por conexión local antes de montar salas públicas. Separa la simulación del bucle de dibujo de [`src/main.rs`](../src/main.rs) y ejecútala a pasos de tiempo fijos. Una instancia anfitriona recibe las acciones de cada jugador, decide apariciones, impactos y botín y envía el estado a los clientes. Empieza sincronizando posiciones y vidas; añade balas y monedas después. Los clientes dibujan el estado recibido en lugar de decidir quién cobró o recibió daño.

**Después:** prueba una desconexión y algo de latencia antes de añadir cuentas, salas o clasificaciones. Interpolar las posiciones recibidas suaviza el dibujo; no necesitas pronosticar todas las balas para el primer prototipo. Mantén el progreso online aparte del perfil local mientras no sepas qué quieres compartir entre modos.

[Volver al README](../README.md#guías-de-personalización)
