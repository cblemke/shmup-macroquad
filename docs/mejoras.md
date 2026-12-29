# Crear una mejora del taller

En este ejemplo vas a añadir un **Estabilizador** permanente de cinco niveles. Sin comprarlo, disparar deja a la nave al 84 % de su velocidad. Cada compra añade dos puntos porcentuales, hasta el 94 %. No cambia la velocidad cuando no disparas. El ejemplo también lee los guardados anteriores sin borrar lo que ya tenía el jugador.

## 1. Guardar el rango sin romper partidas antiguas

En [`src/profile.rs`](../src/profile.rs), añade `pub const MAX_STABILIZER_RANK: u8 = 5;` junto a los otros topes, y `pub stabilizer: u8,` al final de `Profile`. El valor por defecto es cero.

En `decode`, admite `"orbita-v6"` en el primer `match` que lee la cadencia. En el segundo `match version`, amplía el brazo de la versión 5 y lee el rango nuevo solo en la versión 6:

```rust
"orbita-v5" | "orbita-v6" => {
    profile.laser = fields.next()?.parse().ok()?;
    profile.missiles = fields.next()?.parse().ok()?;
    if version == "orbita-v6" {
        profile.stabilizer = fields.next()?.parse().ok()?;
    }
}
```

Añade `|| profile.stabilizer > MAX_STABILIZER_RANK` al `if` que rechaza perfiles inválidos. No metas este campo en el bucle que duplica rangos antiguos: antes no existía y no necesita esa conversión.

En `save`, sustituye la cadena de formato por `"orbita-v6\n{} {} {} {} {} {} {} {} {}\n"` y añade `self.stabilizer` **después** de `self.missiles` en los argumentos de `format!`. Los perfiles anteriores siguen entrando con Estabilizador a cero. No hace falta que el lector acepte campos extra en v5.

## 2. Añadir la mejora al catálogo

En [`src/equipment.rs`](../src/equipment.rs), importa `MAX_STABILIZER_RANK`, añade `Stabilizer,` al enum `ShopUpgrade` y `Self::Stabilizer,` al final de `ITEMS`. Cambia el tamaño del array de 9 a 10. En cada uno de estos métodos, añade el brazo correspondiente **antes** del comodín si lo hay:

| Método | Nuevo brazo |
|---|---|
| `label` | `Self::Stabilizer => "Estabilizador",` |
| `description` | `Self::Stabilizer => "Menos freno al disparar",` |
| `rank` | `Self::Stabilizer => Some(profile.stabilizer),` |
| `max_rank` | `Self::Stabilizer => Some(MAX_STABILIZER_RANK),` |
| `price` (en el `match` de `(base, step)`) | `Self::Stabilizer => (115, 30),` |
| `apply` | `Self::Stabilizer => profile.stabilizer += 1,` |

La primera compra cuesta 115 monedas. El taller ya se ocupa de descontarlas, impedir compras al llegar al tope y hacerlas gratis en modo libre. No necesitas añadir otra pantalla ni guardar desde `apply`.

## 3. Aplicar el rango a la nave

En el `impl Profile` de [`src/equipment.rs`](../src/equipment.rs), añade:

```rust
pub fn firing_speed_factor(&self) -> f32 {
    FIRING_SPEED_FACTOR + 0.02 * f32::from(self.stabilizer)
}
```

En `move_player` de [`src/game/combat.rs`](../src/game/combat.rs), sustituye `travel *= FIRING_SPEED_FACTOR;` por `travel *= self.profile.firing_speed_factor();`. Quita la importación de `FIRING_SPEED_FACTOR` de ese archivo; la constante sigue siendo la referencia base en el equipo y las pruebas.

En `shop` de [`src/view.rs`](../src/view.rs), añade `ShopUpgrade::Stabilizer => ("S", SKYBLUE),` al `match upgrade` de símbolos. El texto y el rango salen del catálogo. Para que siga cabiendo la fila extra del modo libre, cambia `row_step` a `36.0` y las dos alturas de `menu_row` a `35.0`.

## 4. Comprobar la compra y el guardado

- En modo libre, despega sin rango y luego con cinco compras. Compara cuánto avanzas en el mismo tiempo mientras disparas. Comprueba que se rechaza la sexta compra, aunque las mejoras sean gratis.
- La prueba de perfil en [`src/profile.rs`](../src/profile.rs) construye tres perfiles con campos explícitos: pon `stabilizer: 3,` en el que guarda y vuelve a leer, y `stabilizer: 0,` en los dos que espera al migrar. Añade una comprobación para v5:

  ```rust
  assert_eq!(
      Profile::decode("orbita-v5\n401 5 4 8 5 3 6 10").unwrap().stabilizer,
      0
  );
  ```

- Ejecuta `cargo +stable test --locked`. Para probar el cobro y la persistencia en modo normal, usa una copia de tu guardado. El modo libre comprueba el efecto en vuelo, pero no escribe sus compras en el perfil principal.

Para una mejora que dure solo lo que dura el intento, no añadas un campo al guardado. Fíjate en cómo el blindaje usa `Player` en lugar de `Profile`. Si la mejora se consigue en vuelo, consulta [Crear un objeto recogible](objetos.md).

[Volver al README](../README.md#guías-de-personalización)
