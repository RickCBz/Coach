# L Coach 0.3: pool de campeones y recomendación en la selección

## Para qué
En la selección de campeones, el usuario quiere que L Coach le diga **cuál de los campeones que sabe jugar** conviene elegir contra lo que ya eligió el rival, y **por qué** («Katarina esquiva la jaula de Veigar»). Solo recomienda: elegir sigue siendo cosa del jugador o, más adelante, de Listo si el usuario lo activa.

## Objetivos
- La ventana «Abrir» tiene dos pestañas, como Listo:
  - **«Mi pool»** (en: «My pool», pt: «Meu pool»), con tus campeones por línea;
  - **«Opciones»**, con el idioma, la opacidad y mover el panel, tal como están hoy.
- En «Mi pool» hay una línea por rol: Top, Jungla, Mid, ADC, Support y Todos. Cada línea admite hasta **10 campeones**:
  - se agregan con un buscador, como en Listo;
  - se quitan con un clic;
  - el orden es tu prioridad, y el primero es tu principal.
- En la selección (fase `ChampSelect`) el **panel aparece encima del cliente**, en la posición guardada:
  - no toma el foco y deja pasar los clics;
  - muestra el campeón recomendado con su motivo y hasta dos alternativas;
  - desaparece al terminar la selección; el panel de partida sigue igual que hoy.
- Si todavía no hay rival en tu línea, o nada de tu pool lo contrarresta, recomienda tu principal disponible con el motivo «tu principal».
- **Puente con Listo, solo preparado.** Mientras dura la selección, L Coach escribe su recomendación en `%LOCALAPPDATA%\pe.lcoach.app\pick.json` y borra el archivo al terminar. El formato queda documentado en el README. Listo no se toca en esta versión.

- **Bans:** cuando te toca banear, el panel dice «Banea» con hasta 3 campeones. Prioriza los que contrarrestan a los primeros de tu línea y juegan tu rol. Si no hay ninguno, el más jugado en tu línea.
- **Sinergias:**
  - suma puntos a los campeones de tu pool que combinan con lo que ya fijaron tus aliados, según una tabla con motivo (Yasuo con Malphite, Xayah con Rakan…);
  - también suma si tu equipo va casi todo con un tipo de daño y tu campeón aporta el otro. El tipo de daño sale de los ítems que arma cada campeón en `builds.json`.
- **Motivos en es, en y pt:** la tabla de counters y la de sinergias traen los tres idiomas.
- **Puente con Listo, hecho en los dos lados:**
  - L Coach tiene el interruptor «Enviar a Listo (prueba)», encendido por defecto. Apagado, no escribe `pick.json`;
  - `pick.json` lleva también el ban: `{ "champion", "ban", "role", "at" }`;
  - Listo tiene el interruptor «Seguir a L Coach (prueba)», apagado por defecto. Encendido, al elegir o banear usa lo que recomienda L Coach si el archivo tiene menos de 20 s y ese campeón está disponible; si no, sigue con sus líneas como hoy.

## No entra en esta versión
- ARAM y Arena.

## Lo que no puede pasar
- Que L Coach elija, banee o marque un campeón: solo muestra.
- Que use información que el cliente no muestra. Solo cuentan los picks enemigos ya fijados, que el cliente sí muestra.
- Que recomiende un campeón baneado, ya elegido o que no tienes.

## Restricciones
- Todo legal: el cliente de LoL (LCU) se lee de forma local, Riot Match-V5 con la clave del usuario y nada de scrapear sitios de estadísticas.
- No abrir ventanas ni compilar si el usuario está en partida.

## Enfoques
| | Counters | Puente con Listo |
|---|---|---|
| **Elegido** | **A. Tabla con motivos + estadísticas de enfrentamientos.** La tabla da el motivo; las estadísticas desempatan y cubren campeones que no están en la tabla. | **A. Archivo `pick.json`.** Si L Coach no está, el archivo no existe y Listo funciona igual. |
| Descartado | B. Solo estadísticas: sin motivo y con muy pocas partidas por enfrentamiento. | B. Servidor local: más piezas para lo mismo. |
| Descartado | C. Solo la tabla: no se entera de los cambios de parche. | |

El usuario eligió ver la recomendación en el panel sobre el cliente, en vez de la ventana «Abrir» o una notificación. El enfoque A, en los dos puntos, lo elegí yo y el usuario puede cambiarlo.

## Diseño
- **Lectura del cliente (Rust).**
  - Se copia de Listo la búsqueda del `lockfile` (carpetas de instalación por defecto + `platform::client_running`) y la suscripción por WebSocket a `OnJsonApiEvent_lol-champ-select_v1_session` y a la fase del gameflow. Solo lectura.
  - Al empezar la selección pide `/lol-champ-select/v1/pickable-champion-ids` para saber qué campeones tienes.
  - Emite el evento `select` con `{ session, pickable }`, o `null` al terminar, y muestra u oculta el panel. Si ocultaste el panel con el atajo, se respeta.
  - Solo cuenta una selección en la que tengo una acción de pick, lo que deja fuera ARAM y Arena. Si falla el pedido de `pickable`, se dan por disponibles todos.
- **Pool:** `Config.pool: { [rol]: number[] }` en el `config.json` de L Coach, con la `key` numérica de Data Dragon, la misma que usa el cliente.
- **Motor de selección (hoy en Rust, `src-tauri/src/draft.rs`).** `recommend(select, pool, cat, builds, matchups)` devuelve hasta 3 opciones, cada una `{ campeón, motivo }`.
  1. **Mi rol:** sale de `assignedPosition`. Si no hay rol o esa línea está vacía, se usa «Todos».
  2. **Candidatos:** mi línea, en orden, sin los campeones baneados, ya elegidos por cualquiera o que no tengo.
  3. **Rival de línea:** cada enemigo con pick fijado pesa según qué parte de sus partidas juega en mi rol, dato que ya está en `builds.json`. Si no hay datos de ese campeón, pesa poco.
  4. **Puntaje de cada candidato:**
     - suma el peso del rival si mi candidato lo contrarresta según la tabla, y lo resta si es al revés;
     - suma lo que diga la estadística del enfrentamiento cuando hay suficientes partidas;
     - suma un pequeño extra por prioridad en tu lista.
  5. **Sin nada a favor:** tu principal, con el motivo «tu principal».
- **Tabla de counters (`src-tauri/data/counters.json`).**
  - Para cada campeón, quién lo contrarresta y por qué, en una frase en español («Katarina: esquiva la jaula de Veigar con su E»).
  - Cubre los campeones que conozco bien; los más nuevos, como Locke o Yunara, quedan solo con estadísticas.
  - Una prueba comprueba que todos los nombres existen en Data Dragon.
- **Estadísticas de enfrentamientos.**
  - `scripts/builds.ts` agrega a cada jugador su rival de línea (mismo `teamPosition`, otro equipo).
  - `stats.ts` escribe `src-tauri/data/matchups.json` con las partidas y victorias de cada par por rol, guardadas por parche, y se queda con los **últimos 3 parches**.
  - Hace falta una corrida nueva (la próxima, al salir el parche) para tener datos. Mientras tanto se usa solo la tabla.
- **`pick.json`:** `{ "champion": 55, "role": "middle", "at": <ms> }`. Lo escribe un comando de Rust que el panel llama cuando cambia la recomendación.

## Decisiones mías, para que las revises
- El nombre de la pestaña es «Mi pool».
- 10 campeones por línea: caben en dos filas de cinco en la ventana de 420 px.
- Se reordena quitando y volviendo a agregar, sin arrastrar.
- La carpeta del juego no se configura por ahora: se usan las de instalación por defecto, como Listo sin la opción personalizada.
- «Prueba» en los dos interruptores lo leo como «experimental», según el pedido del usuario: «en Listo un botón que siga, PRUEBA LCOACH; en L Coach, PRUEBA LISTO».
- Las estadísticas de enfrentamientos se acumulan de los últimos 3 parches.

## Lo que queda a criterio de quien lo construya
- El estilo de la pestaña y del panel de selección, siguiendo lo que ya existe en L Coach y Listo.
- Los pesos exactos del puntaje, ajustados con pruebas en las que la tabla gana sobre la prioridad y la prioridad decide cuando no hay rival.
