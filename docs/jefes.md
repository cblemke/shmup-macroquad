# Crear un jefe nuevo en Órbita

Vamos a crear **Farol**, un jefe que patrulla de lado a lado y alterna tres patrones de disparo. Para probarlo sin rehacer la campaña, lo pondremos en el sector 2 en lugar de Bastión. El juego seguirá teniendo diez sectores. Farol es un ejemplo de esta guía, no un jefe incluido en la plantilla.

## 1. Elegir el sector y los ataques

En [`src/stage.rs`](../src/stage.rs), añade `Glider,` a `BossForm`. En la entrada de **Núcleo** (sector 2), cambia solo estos campos:

```rust
boss_name: "FAROL",
boss_form: BossForm::Glider,
boss_interval: 1.1,
attacks: &[Fan, Aimed, Curtain],
```

`boss_interval` son los segundos entre ataques. `Fan` abre un abanico, `Aimed` apunta al jugador y `Curtain` dibuja una cortina con un hueco. Mantén al menos un ataque en la lista: `Boss::next_attack` la recorre en bucle.

Deja `boss_hp` como está para la primera prueba. `boss_after` pone un tiempo mínimo: el combate tampoco empieza si aún quedan naves de la oleada en pantalla. El nombre del jefe se muestra en el HUD sin tener que tocar la vista.

## 2. Definir su forma y movimiento

En [`src/boss.rs`](../src/boss.rs), añade `Glider,` al enum privado `Rig`. Después, añade esta rama al `match stage.boss_form` de `Boss::new`:

```rust
BossForm::Glider => (vec2(WIDTH / 2.0, 175.0), 42.0, Rig::Glider),
```

El primer valor es su posición inicial y el segundo, su radio de colisión en píxeles. La salud se calcula con el valor del sector, no con ese radio.

En `Boss::advance`, añade este brazo al `match &mut self.rig`, antes de `_ => {}`:

```rust
Rig::Glider => {
    self.position.x = WIDTH / 2.0 + (self.age * 1.45).sin() * 124.0;
}
```

`self.age` aumenta con el tiempo transcurrido. El seno mantiene el vaivén centrado; `124.0` es cuánto se aleja del centro. No salgas de `advance` tras moverlo: lo que queda del método aplica la cadencia y los ataques elegidos en el sector. El movimiento modifica la misma posición que usan el dibujo, el punto de disparo y la colisión.

## 3. Dibujarlo y comprobar los impactos

En el mismo `impl Boss`, añade un método para que la vista pueda reconocer la forma sin acceder a `Rig`:

```rust
pub fn glider(&self) -> bool {
    matches!(self.rig, Rig::Glider)
}
```

En [`src/view.rs`](../src/view.rs), en `boss_ship`, pon este bloque justo después de calcular `p` y `hull`:

```rust
if boss.glider() {
    draw_poly(p.x, p.y, 6, boss.radius, 30.0, hull);
    draw_poly(p.x, p.y, 6, boss.radius - 6.0, 30.0, PANEL);
    draw_circle(p.x, p.y, 10.0, GOLD);
    return;
}
```

`hull` ya cambia a rojo cuando recibe daño. El `return` evita que se dibuje también la forma genérica. Farol usa la colisión circular y la vida normales: el círculo dorado es decorativo, no un punto débil.

## 4. Probarlo en partida

1. Ejecuta `cargo +stable run --locked` y elige **Modo libre → Sector 2**. Comprueba que Farol se mueve, que los disparos salen desde su posición actual y que siempre hay espacio para esquivar.
2. Dispárale de frente y por los bordes. Baja la salud en el HUD y, al derrotarlo, deben aparecer las monedas y el taller del sector 3. La transición común está en [`src/game/combat.rs`](../src/game/combat.rs) y [`src/game.rs`](../src/game.rs); no tienes que duplicarla.
3. Ejecuta `cargo +stable test --locked`. En [`src/game/tests/progress.rs`](../src/game/tests/progress.rs), la prueba de los diez sectores compara posiciones de los jefes originales del 1 al 7. Cambia `if level < 8` por `if level < 8 && level != 2` y añade una comparación de posición distinta para el sector 2.

## A partir de aquí

- **Un patrón propio:** añade una variante a `Attack` en [`src/stage.rs`](../src/stage.rs), impleméntala en `Boss::fire` y añádela a la secuencia del sector. Parte de `Fan` si solo quieres variar los ángulos. La lógica común ya revisa la posición antes de disparar.
- **Un jefe con fases:** mira cómo `Shutter` separa la animación del blindaje, el daño y el aviso visual, o cómo `Colossus` cambia de pieza al agotar su vida. Si añades una pieza que se pueda golpear, revisa `Boss::hit`, `touches`, `laser_contact_y` y la vida del HUD para que el dibujo y las colisiones coincidan.

[Volver al README](../README.md#guías-de-personalización)
