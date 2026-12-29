# Crear un objeto recogible

Vamos a crear una **Sobrecarga**: al recogerla, las balas normales salen más deprisa durante cuatro segundos. El láser y los misiles no cambian. Una segunda recogida reinicia el contador, y el efecto se pierde al morir o al pasar de sector. Es un ejemplo para añadir a tu copia, no un objeto de la plantilla.

## 1. Guardar y aplicar el efecto

En [`src/equipment.rs`](../src/equipment.rs), añade a `Player` el campo `pub overdrive_left: f32,`. Inicialízalo a `0.0` en `Player::new` y ponlo a cero en `Player::start_sector`.

En [`src/game/pickups.rs`](../src/game/pickups.rs), añade `Overdrive,` a `Loot`. En el `match pickup.loot` dentro de `update_pickups`, añade:

```rust
Loot::Overdrive => {
    self.player.overdrive_left = 4.0;
    self.message = "Sobrecarga: 4 s";
    self.message_time = 1.7;
    0
}
```

El cero es la cantidad de monedas que concede el objeto, no un código de error. Al salir del `match`, la lógica común retira del mapa el objeto recogido. La Sobrecarga usa el alcance de las otras mejoras y el imán no la atrae: solo atrae `Loot::Credits`.

## 2. Usar el contador al disparar

En [`src/game/combat.rs`](../src/game/combat.rs), añade esto a `move_player` junto a los otros contadores:

```rust
self.player.overdrive_left = (self.player.overdrive_left - dt).max(0.0);
```

`dt` son los segundos transcurridos. La pausa no llama a `move_player`, así que no consume el efecto. En `take_hit`, pon `self.player.overdrive_left = 0.0;` **después** de restar una vida: un golpe absorbido por escudo o blindaje no debe quitar la Sobrecarga.

En `fire`, sustituye la asignación de `shot_delay` por:

```rust
let interval = self.profile.shot_interval();
self.player.shot_delay = if self.player.overdrive_left > 0.0 {
    interval * 0.70
} else {
    interval
};
```

Se reduce el intervalo un 30 %, no la velocidad de cada bala. El cambio entra en el siguiente disparo normal, sin reiniciar a la fuerza el que ya estaba esperando.

## 3. Hacer que aparezca

En [`src/game/waves.rs`](../src/game/waves.rs), busca `let reward` en `spawn_enemy`. Sustituye la rama `7 | 24 => Some(Loot::Fuel),` por:

```rust
7 => Some(Loot::Fuel),
24 => Some(Loot::Overdrive),
```

Ahora ese puesto de cada grupo de 28 lleva Sobrecarga en vez de combustible. No añades otro enemigo ni cambias el total de objetos. Al derrotarlo, el combate usa la recompensa que llevaba para dejar el objeto junto a las monedas.

## 4. Dibujar el objeto y avisar de que está activo

En [`src/view.rs`](../src/view.rs), en el `match loot` de `flight`, añade `Loot::Overdrive => ("S", GREEN),`. Reutiliza el contorno y la animación de los demás objetos.

Para el indicador, en `hud` sustituye solo el bloque `match game.mode` por este. El contador usa el espacio de la etiqueta de modo mientras dura el efecto:

```rust
if player.overdrive_left > 0.0 {
    draw_text(
        format!("SOB. {:.1}s", player.overdrive_left),
        287.0,
        26.0,
        16.0,
        GREEN,
    );
} else {
    match game.mode {
        Mode::Free => {
            draw_text("LIBRE", 287.0, 26.0, 16.0, ACCENT);
        }
        Mode::Expert => {
            draw_text("EXPERTO", 287.0, 26.0, 16.0, GOLD);
        }
        Mode::Normal => (),
    }
}
```

## 5. Probarlo

Ejecuta `cargo +stable run --locked` y entra al sector 1 en modo libre. Para que el objeto aparezca enseguida mientras pruebas, intercambia temporalmente los puestos 24 y 0 de la tabla de recompensas; no dejes dos ramas con el mismo puesto. Derriba la nave y recoge la **S**. Comprueba que las balas salen más a menudo, que el contador se congela al pausar y que desaparece al morir o al cambiar de sector. Ejecuta también `cargo +stable test --locked` con los puestos definitivos.

Si quieres que el efecto se conserve entre intentos y se compre con monedas, sigue la guía [Crear una mejora del taller](mejoras.md). Ese estado ya no pertenece al piloto, sino al perfil.

[Volver al README](../README.md#guías-de-personalización)
