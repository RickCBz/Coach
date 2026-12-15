# L Coach

Consejos de build en tiempo real para League of Legends, y qué elegir en la selección de campeones. Durante la partida mira lo mismo que ves con <kbd>Tab</kbd> (ítems, K/D/A, runa principal y rol de los 10 jugadores) y te sugiere hasta 3 ítems para contrarrestar al enemigo, con el motivo de cada uno. No compra nada, no ve posiciones ni información oculta: tú decides.

Es la app hermana de [Listo](https://github.com/RickCBz/Listo).

## Uso

1. Abre L Coach: queda en la bandeja de Windows.
2. Pon LoL en modo de ventana **Sin bordes** (en pantalla completa el panel no se ve).
3. Al empezar la partida aparece un panel a la derecha. <kbd>Ctrl+Shift+B</kbd> lo muestra u oculta.
4. El panel muestra tu inicio, luego tu primer ítem y, desde ahí, qué considerar según lo que arma el enemigo: 3 ítems numerados del más importante al menos.
   - **1, si no tienes botas:** las que más arma tu campeón (Yone, Grebas del Berserker) o, si el enemigo pide otras que tu campeón también arma, esas, con el motivo.
   - **Hasta el minuto 14** pesa más tu rival de línea; después, todo el equipo enemigo. Contra 3 o más campeones con mucho control (Leona, Nautilus, Lissandra…) sugiere tenacidad, como las Botas de Mercurio, y dice quiénes.
   - **Después, el núcleo que te falta:** lo que tu campeón arma en la mitad o más de sus partidas (Yone, Filo del Infinito). Luego lo que contrarresta, solo entre lo que tu campeón arma: un ítem que solo suma armadura o RM (Jak'Sho) necesita que lo arme en 1 de cada 10 partidas; uno de efecto puntual (antisanación, tenacidad) entra aunque lo arme poco.
   - **Lo que falta** hasta tres es lo que más arma tu campeón. Un ítem que ya se mostraba se queda en su lugar salvo que otro lo supere con claridad.
   - **Solo lo que la tienda te deja comprar:** nada del grupo de un ítem que ya tienes (con la Fuerza de la Trinidad, no el Guantelete del Hijo del Hielo), y los tres se pueden tener juntos (nunca Cuchilla Oscura y Recordatorio Mortal a la vez).
   - Los motivos usan el género del campeón: «Jinx está fedeada».

   Debajo van:
   - **Win condition:** siempre hay una en cada equipo. Es el que va por delante; si nadie, el que mejor escala; si tampoco, el que más oro lleva en ítems. En tu equipo puede ser «Tú eres la win condition». La del enemigo cuenta los objetivos que mató.
   - **Tips:** avisos sobre lo que ya llevas, como un ítem que tu campeón no arma, curación contra cortacuras, botas que no encajan, el inventario lleno con un Doran o la falta de un Centinela de Control.
   - **La línea de oro:** se pone dorada oscura cuando te alcanza para un componente y dorada brillante cuando te alcanza el ítem completo.

   Para que alcances a leerlo, el panel cambia como mucho cada 10 segundos. El oro va al día. Si compras o vendes algo, o si ya te alcanza para un ítem, cambia al toque.
5. En la pestaña «Opciones» de la ventana «Abrir» eliges la prioridad de la selección, el idioma (español, inglés o portugués), la opacidad del panel (50 % al inicio) y dónde va: «Mover panel» muestra un ejemplo que arrastras adonde quieras. «Restablecer» vuelve la opacidad, la posición y la prioridad a las de fábrica, sin tocar tu pool ni el idioma.

### Champion pool y la selección de campeones

En la pestaña «Champion pool» armas hasta 10 campeones por línea (Top, Jungla, Mid, ADC, Support y Todos). El primero de cada línea es tu principal. Para cambiar el orden, arrastra un campeón a otra posición (o selecciónalo con Tab y usa ← y →).

«Traer mis campeones» lo arma con la maestría de la cuenta abierta en el cliente de LoL: en «Todos», tus 10 con más puntos; en cada línea, los que juegas ahí según las estadísticas del parche (al menos el 20 % de sus partidas), de más a menos puntos. Un campeón sin partidas suficientes en las estadísticas queda solo en «Todos». Si ya tienes pool, pide confirmar antes de reemplazarlo. Si el pool está vacío, L Coach lo llena solo la primera vez que encuentra el cliente abierto.

En la selección de campeones, cuando te toca elegir, el panel recomienda el mejor de tu pool (nunca elige por ti):

- **Contra quién:** cada rival pesa según cuánto juega en tu línea (lo dicen las estadísticas del parche). Suma si tu campeón lo contrarresta en la tabla de [counters.json](src-tauri/data/counters.json) o si le gana en las partidas de Challenger y Grandmaster (con 30 o más). Resta si el rival contrarresta a tu campeón.
- **Con quién:** suma si combina con un aliado ya fijado ([synergies.json](src-tauri/data/synergies.json)) o si tu equipo va casi todo con un solo tipo de daño y tu campeón aporta el otro.
- **Sin nada de eso** (por ejemplo, si eliges primero): tu principal.
- **Prioridad** (en «Opciones») cambia qué pesa más: *Equilibrado* (todo lo anterior), *Hacer counter* (ganarle a tu rival de línea), *Sinergia con tu equipo* (combinar con tus aliados y equilibrar el daño) o *Tu principal (salvo counter)* (tu primero de la línea, salvo que el rival lo contrarreste).
- **Si te toca banear:** los que contrarrestan a los primeros de tu línea, y si no hay ninguno conocido, los más jugados de tu línea. Nunca un campeón de tu pool.

No recomienda lo que ya está fijado, baneado o marcado por un aliado, ni campeones que no tienes. En ARAM no hay turnos y el panel no muestra nada.

### Listo puede elegir lo que recomienda L Coach

En la selección, L Coach siempre escribe su recomendación en `%LOCALAPPDATA%\pe.lcoach.app\pick.json`. La opción está solo en Listo: es Listo quien se vincula con L Coach.

```json
{ "champion": 55, "ban": null, "role": "middle", "at": 1796854101190 }
```

- `champion` o `ban`: id del campeón (el `key` de Data Dragon), según si te toca elegir o banear; el otro va en `null`.
- `role`: la línea que asignó el cliente (`top`, `jungle`, `middle`, `bottom`, `utility`; `any` si no hay).
- `at`: milisegundos desde 1970. Se renueva cada segundo mientras dura la selección.

El archivo se borra al terminar la selección y cuando ya fijaste tu campeón. Si ocultas el panel con el atajo, se sigue escribiendo.

En Listo, «Vincular con L Coach» usa ese campeón si el archivo tiene menos de 20 s y el campeón está libre; si no, sigue con sus propias líneas.

## Desarrollo

Requisitos: Node 22, Rust estable y Visual Studio Build Tools (C++).

```powershell
npm install
npm run tauri dev           # app en modo desarrollo
cd src-tauri; cargo test    # pruebas del motor y de la app
npm test                    # pruebas del script de estadísticas
npm run tauri build         # instalador NSIS en src-tauri/target/release/bundle
npm run stats               # builds del parche (ver abajo)
```

Todo lo que corre durante la partida es Rust, sin WebView: así la app ocupa pocos MB mientras juegas. Angular solo dibuja la ventana «Abrir», que existe mientras está abierta.

- [src-tauri/src/coach.rs](src-tauri/src/coach.rs): el motor de ítems. Calcula la amenaza del equipo enemigo y puntúa los ítems; `RULES` dice contra qué sirve cada ítem y `GROUPS` qué ítems no se pueden tener juntos (de la [wiki de LoL](https://wiki.leagueoflegends.com/en-us/Item_group)). Revisar los dos en cada parche: una prueba avisa si un ID desaparece.
- [src-tauri/src/draft.rs](src-tauri/src/draft.rs): la recomendación en la selección. Puntúa tu pool y los bans con las tablas [counters.json](src-tauri/data/counters.json) y [synergies.json](src-tauri/data/synergies.json) (en es, en y pt), para revisar y ampliar a mano.
- [src-tauri/src/golden.rs](src-tauri/src/golden.rs): prueba el motor con [golden.jsonl](src-tauri/fixtures/golden.jsonl), escenarios con su respuesta esperada (partidas reales anonimizadas, bans, prioridades…). Si cambias reglas a propósito, el fallo dice qué escenario cambió; revísalo y regrábalo con `LCOACH_GOLDEN_WRITE=1 cargo test golden`.
- [src-tauri/src/panel.rs](src-tauri/src/panel.rs): el panel sobre el juego, una ventana de Windows dibujada con GDI. [view.rs](src-tauri/src/view.rs) arma sus textos en los tres idiomas.
- [src-tauri/src/ddragon.rs](src-tauri/src/ddragon.rs): ítems, campeones e íconos del parche desde Data Dragon, guardados en `%LOCALAPPDATA%\pe.lcoach.app\ddragon`.
- [src-tauri/src/live.rs](src-tauri/src/live.rs): lee la partida desde la API local del juego (`127.0.0.1:2999`) y guarda una captura por minuto en `%LOCALAPPDATA%\pe.lcoach.app\capturas` para afinar las reglas.
- [src-tauri/src/client.rs](src-tauri/src/client.rs): lee la selección de campeones del cliente de LoL (lockfile y API local, solo consultas: nunca elige ni banea). `LCOACH_LEAGUE_DIR` cambia la carpeta donde busca el lockfile, para probar con un cliente falso.
- [src-tauri/src/lib.rs](src-tauri/src/lib.rs): bandeja, atajo, ventana «Abrir», qué muestra el panel y `pick.json`.
- [scripts/stats.ts](scripts/stats.ts): arma `src-tauri/data/builds.json` (inicio, primer ítem e ítems que arma cada campeón por rol) con partidas de Challenger y Grandmaster del parche actual, y `src-tauri/data/matchups.json` (quién le gana a quién en cada línea, de los 3 últimos parches), desde la API oficial de Riot (Match-V5). Se corre una vez por parche con una clave de [developer.riotgames.com](https://developer.riotgames.com) en la variable `RIOT_API_KEY`; tarda alrededor de media hora. La clave nunca se guarda en el repo.
- [site](site): página de descarga, publicada en GitHub Pages ([pages.yml](.github/workflows/pages.yml)). En la sección «Liviana» falta la cifra de RAM: buscar `PENDIENTE-RAM` en `site/index.html`.

### Publicar una versión

Sube `version` en `package.json`, agrega su sección en [CHANGELOG.md](CHANGELOG.md) (el workflow falla sin ella y la usa como notas), une a `master` y crea el tag `vX.Y.Z`. [release.yml](.github/workflows/release.yml) compila el instalador y publica `latest.json`, que es lo que lee el botón «Buscar actualización». El actualizador verifica la firma con la clave pública de `tauri.conf.json`; la privada es `~/.tauri/lcoach.key` (propia de L Coach, no la de Listo). El repositorio necesita los secretos `TAURI_SIGNING_PRIVATE_KEY` (el contenido de ese archivo) y `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.

### Privacidad

L Coach no envía datos personales ni de uso. Solo se conecta a:

- la API local del juego en tu propia PC (`127.0.0.1:2999`);
- la API local del cliente de LoL en tu propia PC (el puerto y la clave del lockfile), solo para leer la selección de campeones y la maestría de tu cuenta;
- `ddragon.leagueoflegends.com`, el CDN público de Riot, para los datos e imágenes de los ítems.

Las capturas de partidas se quedan en tu PC. El botón «Apoyar» abre Ko-fi en tu navegador solo cuando haces clic.

## Licencia

[MIT](LICENSE).

L Coach isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
