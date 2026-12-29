# Crear un enemigo nuevo en Órbita

Vamos a crear una **Avispa**: desciende en zigzag, dispara dos veces en abanico y deja 16 monedas. Aparece por primera vez en el sector 3. El ejemplo usa figuras de Macroquad para que puedas probarlo sin preparar sprites.

Los fragmentos muestran qué añadir o sustituir en cada función. Completa los pasos antes de compilar: al añadir una variante, Rust te indicará qué bloques `match` aún no la contemplan.

## 1. Darle un tipo, un tamaño y vida

En [`src/game/enemies.rs`](../src/game/enemies.rs), añade `Wasp,` a `EnemyKind`. En el `match` de `Enemy::new` añade:

```rust
EnemyKind::Wasp => (16.0, 3 * HP_UNIT),
```

El primer valor es el radio de colisión en píxeles. El segundo es la vida en unidades internas. Un disparo inicial hace 7 unidades de daño, así que hacen falta cinco impactos de ese disparo para derribar a la Avispa.

## 2. Moverla en zigzag

En el primer `match` de `Enemy::advance`, añade su velocidad vertical base:

```rust
EnemyKind::Wasp => 126.0,
```

Un poco más abajo, en la rama `if self.kind != EnemyKind::Battery`, sustituye solo la línea que asigna `self.position.x` por:

```rust
let (amplitude, frequency) = if self.kind == EnemyKind::Wasp {
    (58.0, 3.3)
} else {
    (28.0, 2.1)
};
self.position.x = self.origin_x + (self.age * frequency).sin() * amplitude;
if self.kind == EnemyKind::Wasp {
    self.position.x = self.position.x.clamp(self.radius, WIDTH - self.radius);
}
```

`origin_x` es el centro del vaivén y `age` es el tiempo desde que apareció. La amplitud controla cuánto se abre el zigzag; la frecuencia, lo rápido que cambia de lado. No añadas un `return` después de moverla: la Avispa tiene que llegar al código de disparo. Si quieres un enemigo que solo se esquive, fíjate en `Drifter`, que vuelve antes de disparar.

## 3. Elegir su disparo

En el mismo `Enemy::advance`, añade esta rama al `match` que calcula `(fan, salvos, spacing, recovery, radius)`, **antes** de la rama `_`:

```rust
EnemyKind::Wasp => (&[-0.22, 0.0, 0.22], 2, 0.18, 1.8, 5.0),
```

Cada salva tiene tres balas, con esos ángulos en radianes respecto a la dirección de apuntado. Salen dos salvas separadas por 0,18 segundos y luego la Avispa espera 1,8 segundos antes de repetir. La lógica común solo le deja disparar si está por encima del jugador y su punto de disparo no ha pasado de `ENEMY_FIRE_LIMIT_Y`. En modo experto, el juego añade automáticamente la segunda tanda de balas.

## 4. Hacer que aparezca y suelte monedas

En `Game::spawn_enemy` de [`src/game/waves.rs`](../src/game/waves.rs), inserta esta rama **después** de la que elige `EnemyKind::Rammer` y **antes** de `else if self.level == 1`:

```rust
} else if self.level >= 3 && index % 9 == 4 {
    EnemyKind::Wasp
```

Con esto la Avispa puede ocupar los puestos 4, 13, 22… de la oleada, contando desde cero, salvo que un enemigo especial tenga prioridad. Sustituye una nave de la oleada principal en lugar de sumar otra, conserva su carril y usa el mismo sistema de objetos de mejora.

Para que dé 16 monedas, añade `EnemyKind::Wasp => 16,` al `match` de `let amount` en `update_shots` de [`src/game/combat.rs`](../src/game/combat.rs). Las monedas se sueltan al destruirla y hay que recogerlas; no van directamente al saldo.

## 5. Darle una silueta

En [`src/view.rs`](../src/view.rs), dentro de `flight`, añade este brazo al `match enemy.kind`, antes de `_ => {}`:

```rust
EnemyKind::Wasp => {
    draw_triangle(
        p + vec2(0.0, r),
        p + vec2(-r, -r * 0.65),
        p + vec2(r, -r * 0.65),
        hull,
    );
    draw_circle(p.x, p.y - 3.0, 3.5, GOLD);
    continue;
}
```

`p` es su posición y `r` su radio. `hull` conserva el destello rojo al recibir un impacto. El `continue` evita que se dibuje también la nave genérica. Si luego quieres usar un PNG, sigue la [guía de gráficos](graficos.md#cambiar-un-enemigo-o-un-jefe).

## 6. Probar y ajustar

- Ejecuta `cargo +stable run --locked` desde la raíz y elige el sector 3 en **modo libre**. La Avispa es el triángulo con el centro dorado. Comprueba el zigzag, el intervalo entre salvas y el botín al destruirla.
- Juega también el sector 2 para confirmar que no aparece y revisa que al esquivar la Avispa todavía puedas evitar los disparos de las otras naves.
- Ejecuta `cargo +stable test --locked`. Con esta aparición, el recuento de blindadas del sector 3 en `early_sectors_favour_one_shot_ships_over_armoured_ships`, en [`src/game/tests/waves.rs`](../src/game/tests/waves.rs), cambia de 10 a 8 en los primeros 24 puestos. Actualiza esa expectativa y, si vas a conservar el enemigo, añade una comprobación de sus tres apariciones.
- Para un segundo diseño, parte de un comportamiento existente: `Battery` se detiene antes de disparar, `Rammer` intenta interceptar al jugador y `Carrier` despliega otras naves. Para ajustar la frecuencia y dificultad del sector, consulta la [guía de balance](balance.md#oleadas-y-jefes).

[Volver al README](../README.md#guías-de-personalización)
