# Ajustar la dificultad y la economía

Cambia un parámetro cada vez y prueba el mismo sector con el mismo equipo. El **modo libre** permite preparar ese equipo sin gastar monedas ni modificar la campaña. Para comprobar que un precio funciona con una partida real, usa el modo normal o experto: el taller libre siempre cobra cero.

## Movimiento y armas

1. En [`src/equipment.rs`](../src/equipment.rs), cambia `FIRING_SPEED_FACTOR` para ajustar cuánto frena la nave al mantener pulsado el disparo. `0.84` conserva el 84 % de la velocidad, incluidos los propulsores; `1.0` quita el freno.
2. Para ajustar el equipo base y sus mejoras, busca `Player::travel`, `Profile::shot_interval` y `Profile::bullet_damage` en el mismo archivo. Un intervalo menor significa que sale una bala más a menudo.
3. Prueba mantener el disparo entre salvas y soltarlo para esquivar. Repite con y sin combustible.

## Oleadas y jefes

1. Abre [`src/stage.rs`](../src/stage.rs) y elige una entrada de `STAGES`. `spawn_interval` son los segundos entre apariciones de la oleada principal y `wave_size` es cuántas aparecen.
2. Si quieres que el jefe llegue antes, revisa también `boss_after`: es un tiempo **mínimo** y el jefe sigue esperando a que termine la oleada y no queden enemigos en pantalla.
3. Para ajustar el combate, cambia `boss_hp`, `boss_interval`, `bullet_speed` o el orden de `attacks`. Empieza por una variable. Los jefes con fases tienen reglas propias en [`src/boss.rs`](../src/boss.rs); en Coloso, por ejemplo, los ataques se reparten entre sus tres sistemas.

## Precios

En `ShopUpgrade::price`, en [`src/equipment.rs`](../src/equipment.rs), cada rango permanente cuesta `base + step * rango + 2 * rango²`. El rango de la fórmula es el que ya tiene el jugador: la primera compra usa cero. Cambia la base para ajustar la entrada, o el coeficiente cuadrático para cambiar sobre todo los últimos rangos. Las licencias de arma tienen un precio fijo por nivel; el combustible y el blindaje tienen un precio fijo por compra.

Para comparar economías, apunta cuántas monedas recoges en dos o tres intentos y qué compras puedes hacer con ellas. No hace falta que el jugador llegue al último jefe para comprobar si las primeras mejoras están a su alcance.

[Volver al README](../README.md#guías-de-personalización)
