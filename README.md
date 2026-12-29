# Shmup en Rust y Macroquad

Este proyecto nació como un ejercicio para aprender Rust y [Macroquad](https://macroquad.rs/) haciendo un juego de naves de desplazamiento vertical. La idea es que también sirva como punto de partida para tu propio juego: puedes empezar cambiando una oleada o un disparo sin tener que montar la ventana y los controles desde cero. Órbita dibuja las naves, las balas y las explosiones con figuras geométricas de serie, y puedes sustituir parte de ese arte por tus propias imágenes.

Empiezas con **tres vidas** y un disparo recto. Hay diez sectores, cada uno con su jefe. Los enemigos dejan monedas para gastar en el taller y, a veces, objetos que puedes usar en el momento.

![Partida en el primer sector: la nave dispara entre varios enemigos, balas moradas y una mejora de cadencia.](docs/orbita.png)

## Descargar y jugar

En **Windows de 64 bits**, puedes descargar el [ZIP de Órbita para Windows](https://github.com/cblemke/shmup-macroquad/releases/latest/download/orbita-windows-x64.zip), extraerlo y abrir `shmup.exe` sin instalar Rust. El ZIP de la versión 0.1.1 contiene los dos sectores originales; para jugar los diez sectores y usar las mecánicas nuevas, compila el código fuente actual.

### Ejecutar desde el código fuente

Necesitas [Rust estable y Cargo](https://www.rust-lang.org/tools/install) y un entorno gráfico de escritorio. En Debian o Ubuntu, instala las dependencias nativas si no las tienes:

```bash
sudo apt install build-essential pkg-config libudev-dev libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev
```

Descarga el código y ejecútalo:

```bash
git clone https://github.com/cblemke/shmup-macroquad.git
cd shmup-macroquad
cargo +stable run --locked
```

También puedes descargar el ZIP desde **Code → Download ZIP** en GitHub. Descomprímelo y ejecuta el último comando desde la carpeta que contiene `Cargo.toml`. Para compilar con optimizaciones, usa `cargo +stable build --release --locked`.

### Compilar tu propio ejecutable de Windows

Si ya tienes el código, no necesitas descargar la versión de GitHub. Instala [Rust en Windows](https://www.rust-lang.org/tools/install) y la carga de trabajo **Desarrollo para el escritorio con C++** de Visual Studio o Build Tools (incluye MSVC y el SDK de Windows). Abre **Developer PowerShell for VS** en la carpeta que contiene `Cargo.toml` y ejecuta:

```powershell
rustup toolchain install stable-x86_64-pc-windows-msvc
cargo +stable-x86_64-pc-windows-msvc build --release --locked --target x86_64-pc-windows-msvc
.\target\x86_64-pc-windows-msvc\release\shmup.exe
```

Los dos primeros comandos necesitan acceso a Internet si faltan el toolchain o las dependencias. Ejecuta el juego desde la raíz del proyecto si quieres que lea tus PNG en `assets/`. En WSL, un `cargo build` sin destino genera un ejecutable de Linux, no un `.exe`. Abre el `shmup.exe` de `target/x86_64-pc-windows-msvc/release/`: el `shmup.d` es un archivo de dependencias de Cargo, y el antiguo binario de `target/x86_64-pc-windows-gnu/` no es el ejecutable MSVC.

| Acción | Teclado | Mando |
|---|---|---|
| Mover la nave | WASD o flechas | Stick izquierdo o cruceta |
| Disparar | Espacio | A o RB |
| Activar propulsores | Shift (Mayús) | RT |
| Pausar | Esc o P | Start |
| Elegir en los menús | Arriba/abajo o W/S | Stick izquierdo o cruceta |
| Confirmar | Intro o Espacio | A |
| Restaurar progreso (solo en el título) | Clic en el botón o R | Y |

Mantener pulsado el disparo reduce la velocidad de la nave un **16 %**, también con los propulsores activos. Al soltarlo recuperas la velocidad al instante. Los nombres de botones del mando siguen la disposición de Xbox.

Si juegas en **WSL** y el título no detecta el mando, abre el ejecutable nativo de Windows con el mando conectado al equipo. La ventana de Linux puede abrirse en Windows, pero eso no implica que WSL reciba el dispositivo.

## Modos de juego

- **Partida normal:** recorres los diez sectores y compras mejoras con las monedas que recoges. En los dos primeros sectores predominan las naves pequeñas que caen con un disparo; las blindadas que disparan ráfagas son menos frecuentes.
- **Modo libre:** elige uno de los diez sectores desde el título y prepara la nave en el taller. Todas las mejoras son gratis. La fila **Potenciador temporal** recorre los niveles del 0 al 4 sin tener que recogerlos, y puedes repostar hasta llenar el depósito. Las compras y monedas de este modo no se guardan ni alteran la campaña. Para cambiar de sector durante una prueba, pausa, vuelve al título y entra otra vez en modo libre.
- **Modo experto:** comparte las monedas y mejoras guardadas con la partida normal. Los enemigos y jefes añaden una segunda tanda de balas más lenta, y los racimos y misiles sueltan el doble de fragmentos. Las naves sin armas siguen sin disparar.

## Mejoras, propulsores y sectores

| Durante el vuelo | Qué hace |
|---|---|
| Arma (A) | Cada recogida añade un nivel al disparo normal, hasta un máximo de 4. Se conserva entre sectores y vuelve a cero al perder una vida. |
| Escudo (E) | El escudo azul protege de los impactos durante cinco segundos. Otra recogida reinicia el contador. Pausar detiene el contador. |
| Combustible (C) | Llena parte de la barra. Mantén Shift o RT mientras te mueves para acelerar; cuando se agota, la nave recupera su velocidad normal. |

El **taller** abre entre sectores y después de cada intento, aunque no hayas derrotado al primer jefe. Las monedas que recoges se guardan automáticamente. **Cadencia**, **Cañones**, **Maniobrabilidad**, **Depósito** e **Imán de monedas** tienen **20 niveles** cada uno. Las primeras compras cuestan entre **90 y 120 monedas**; los precios suben más deprisa en los rangos altos. Cada escalón aporta la mitad que antes y el máximo de potencia no cambia. El imán solo atrae monedas. Puedes recoger armas, escudos y combustible a menos de 30 píxeles de la nave, frente a los 20 píxeles de las monedas sin contar la atracción del imán.

### Potenciadores y armas especiales

En cada grupo de 28 enemigos de la oleada principal, seis llevan un objeto y tres de esos son potenciadores de arma. Los cuatro niveles están disponibles desde el principio. Si recoges otro potenciador al llegar al máximo, recibes 12 monedas.

| Nivel temporal | Mejora acumulada del disparo normal |
|---|---|
| 1 | Dos disparos rectos |
| 2 | Añade dos disparos diagonales |
| 3 | Abre más las dos diagonales |
| 4 | Los dos disparos rectos se convierten en cuatro |

El **láser** y los **misiles dobles** se compran por separado en el taller. La primera compra desbloquea el arma y las siguientes la mejoran, hasta **nivel 10** en cada una. Se activan al mantener pulsado el disparo y no se pierden al morir.

- **Láser:** aumenta el daño en cada nivel. Hasta el nivel 9 se corta en el primer enemigo; en el **nivel 10** atraviesa enemigos, sin saltarse las protecciones de los jefes.
- **Misiles dobles:** cada nivel aumenta el daño y la velocidad de vuelo de los misiles, y reduce la espera entre pares.

Por **30 monedas** puedes repostar medio depósito una vez por visita, hasta el límite del tanque. El combustible sobrante se conserva al perder una vida y al cambiar de sector, pero no al empezar otro intento. El **Blindaje** dorado aguanta un golpe y tampoco pasa a otro intento. Si llevas también el escudo azul, este absorbe el impacto sin gastar el blindaje.

### Restaurar el progreso

En la pantalla de título, pulsa **Restaurar progreso** y confirma. Vuelves al sector 1 con el equipo inicial, sin compras ni monedas. **Cancelar** no cambia el guardado. Para probar desde cero sin perder tu partida, cierra el juego y renombra el archivo en lugar de restaurarlo desde el menú.

El guardado está en `%LOCALAPPDATA%\orbita\progreso.txt` en Windows y en `$XDG_DATA_HOME/orbita/progreso.txt` (por defecto, `~/.local/share/orbita/progreso.txt`) en Linux. Windows y WSL guardan perfiles independientes. Los antiguos rangos con tope 10 de cadencia, cañones, maniobrabilidad, depósito e imán se duplican al cargar. Si ya tenías licencias de arma, las dos primeras pasan a ser niveles de láser y las dos siguientes, niveles de misiles.

El tiempo mínimo antes del jefe va de **53 segundos** en el primer sector a **130 segundos** en el último, y el jefe espera a que termine la oleada. La zona de impacto de tu nave tiene un radio de 7,5 píxeles. Los enemigos dejan de disparar cuando su punto de disparo pasa del 72 % de la altura; las balas que ya están en pantalla siguen su curso. Algunas naves del primer sector caen con una sola bala, pero el Centinela alterna sus abanicos con disparos hacia tu posición. Desde el sector 3 se cruzan restos y naves sin armas que puedes esquivar o destruir. También puede aparecer una nave de rescate muy rápida, marcada con una cruz: derribarla te da una vida directamente. Desde el 8, las lanzaderas descienden despacio y sueltan embestidoras mientras siguen intactas.

- **Cerrojo (6):** solo puedes dañar el núcleo cuando se abre el blindaje.
- **Tenaza (7):** destruye los dos brazos. Después la cabeza se vuelve vulnerable y dispara más deprisa.
- **Serpiente (8):** las cuatro secciones serpentean de lado a lado. Destruyes la sección activa y aparece la siguiente detrás; entre tanto te lanza embestidoras.
- **Coloso (9):** entras en el casco. Las paredes limitan el movimiento lateral mientras destruyes el propulsor, la refrigeración y el reactor. Cada sistema tiene su propio patrón de ataque.
- **Espectro (10):** una nave pequeña y ágil con salvas, misiles y un láser anunciado. Dispara más deprisa al quedarse con menos de media vida. Durante el combate entran parejas de naves frágiles: una suelta una mejora de arma y la otra un escudo. Si pierdes una vida, la siguiente pareja llega antes para que puedas recuperar equipo.

Si aún te quedan vidas, la nave reaparece parpadeando con protección temporal. Al perder la última vida, la explosión y el fundido preceden a la pantalla de reintento. Al derrotar a un jefe, la fanfarria empieza en la recogida de monedas y continúa si entras al taller antes de que termine. Al derrotar a Espectro, después de recoger las últimas monedas, la nave vuela sola durante los créditos. Allí ves las mejoras compradas, los enemigos y jefes derrotados, las monedas recogidas, las vidas perdidas y el tiempo del intento. El tiempo incluye el taller y la recogida de monedas, pero no la pausa ni los créditos.

## Cómo funciona

1. [`src/main.rs`](src/main.rs) abre la ventana y ejecuta el bucle: leer controles, actualizar el juego, dibujar y ceder el turno a Macroquad con `next_frame().await`. El tiempo transcurrido entre fotogramas determina cuánto se mueven los objetos.
2. [`src/input.rs`](src/input.rs) convierte los eventos de teclado y de [Gilrs](https://docs.rs/gilrs/) en las mismas acciones. La lógica del juego no tiene que saber de qué dispositivo vienen.
3. [`src/game.rs`](src/game.rs) contiene el estado de la partida y coordina cada fotograma. Sus módulos separan las reglas:

   | Si quieres cambiar… | Abre |
   |---|---|
   | La vida, el movimiento o el tiro de una nave enemiga | [`game/enemies.rs`](src/game/enemies.rs) |
   | Cuándo salen las naves o entra el jefe | [`game/waves.rs`](src/game/waves.rs) |
   | Las armas del jugador, las colisiones o lo que sueltan los enemigos | [`game/combat.rs`](src/game/combat.rs) |
   | El alcance de recogida o el efecto de un objeto | [`game/pickups.rs`](src/game/pickups.rs) |
   | La navegación por menús o la compra en el taller | [`game/menus.rs`](src/game/menus.rs) |
   | Las pruebas de combate, oleadas y progresión | [`game/tests/`](src/game/tests/) |
4. [`src/view.rs`](src/view.rs) dibuja el estado actual. La nave se forma con triángulos, los impactos en enemigos se marcan en rojo y el HUD muestra vidas, escudos, mejoras y puntos disponibles.
5. [`src/stage.rs`](src/stage.rs) contiene los tiempos, las oleadas y los ataques de cada sector. [`src/boss.rs`](src/boss.rs) implementa las fases y los puntos débiles. [`src/equipment.rs`](src/equipment.rs) reúne las compras y los valores del equipo.
6. [`src/profile.rs`](src/profile.rs) guarda el saldo y las mejoras permanentes. [`src/audio.rs`](src/audio.rs) reproduce música y efectos a partir del estado del juego.

## Guías de personalización

- [Textos, HUD y menús](docs/interfaz.md): cambia etiquetas como `BLIND`, colores y barras sin tocar las reglas del juego.
- [Música y efectos](docs/audio.md): sustituye las pistas de vuelo, de jefe, de fin de sector y de créditos; prepara un bucle y ajusta los volúmenes.
- [Gráficos, animaciones y retratos](docs/graficos.md): añade tu propio arte y prueba un diálogo en el taller.
- [Crear un enemigo](docs/enemigos.md): paso a paso, desde el movimiento y el disparo hasta su aparición y sus recompensas.
- [Crear un jefe](docs/jefes.md): crea un jefe que patrulla de lado a lado, elige sus ataques y pruébalo en modo libre.
- [Crear un objeto recogible](docs/objetos.md): añade una Sobrecarga de disparo, del botín al indicador en el HUD.
- [Crear una mejora del taller](docs/mejoras.md): instala un Estabilizador y conserva la compatibilidad con los guardados anteriores.
- [Oleadas, dificultad y economía](docs/balance.md): ajusta la velocidad de la nave, los precios y la entrada de los jefes.

## Ideas para ampliarlo

[Empieza aquí para ampliar Órbita](docs/ampliar.md): tres primeros prototipos para una nave transformable, una novela visual entre sectores o un cooperativo online.

- **Ajustar la dificultad.** Cambia el ritmo de las oleadas y la salud de los jefes en [`stage.rs`](src/stage.rs), o la cadencia y los precios del taller en [`equipment.rs`](src/equipment.rs).
- **Añadir otro sector.** Copia una entrada de `STAGES` en [`stage.rs`](src/stage.rs), amplía el tamaño del array y adapta el tiempo y los ataques. El taller y el final usan el número de sectores de ese array.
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
