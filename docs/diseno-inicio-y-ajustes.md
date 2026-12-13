# L Coach 0.2: inicio por campeón, consejos según el peligro real y ajustes

## Por qué
En la primera partida real (Bel'Veth jungla, 10/4/3) salieron tres fallas:

1. **Ítems de maná a un campeón sin maná.** Le sugirió Corazón de Hielo a Bel'Veth hasta el minuto 13. Ya está corregido: un campeón sin maná descarta los ítems con maná.
2. **Ángel Guardián desde el minuto 0 y toda la partida.** El motor reacciona a «hay asesinos enemigos» aunque vayan 0/0/0 y tú 10/4.
3. **Sin inicio ni primer ítem.** En el minuto 0 sugiere ítems de 3000 de oro, cuando lo que sirve es el inicio y el primer ítem que usa tu campeón.

Además, el usuario pidió poder mover el panel, cambiar el idioma y ajustar la opacidad.

## Objetivos
- **Antes de tu primer ítem completo:**
  - «Inicio» con los ítems iniciales de tu campeón en tu rol;
  - «Tu primer ítem» con 2 o 3 opciones.
  - Ambos salen de estadísticas reales de partidas de alto elo.
- **Desde tu primer ítem completo:** los consejos situacionales («Considera»), pero solo cuando un enemigo va de verdad fuerte comparado contigo.
- **Ajustes en la ventana «Abrir»:**
  - mover el panel arrastrándolo;
  - idioma (es/en/pt);
  - opacidad del 30 % al 100 %.

## No objetivos
- Build completa ni orden de habilidades.
- Runas: Listo ya las pone.
- Objetivos del mapa.
- Datos de sitios de terceros (u.gg, op.gg, lolalytics): sus términos lo prohíben.

## Enfoques considerados
- **Estadísticas propias con la API oficial de Riot (elegido).** Son datos reales por campeón y rol, y es legal. Cuesta un script de más o menos 1 hora por parche. Para publicar la app hace falta clave de producción.
- **Reglas por rol y clase.** No necesita clave, pero es genérico: no sabe que Bel'Veth va con Matakrakens.
- **Sitios de estadísticas.** Descartado por sus términos de uso.

## Diseño

### 1. Script de estadísticas (`scripts/stats.mjs`)
- **Cuándo y cómo se corre:** a mano, una vez por parche: `node scripts/stats.mjs`.
- **Clave:** la lee de la variable de entorno `RIOT_API_KEY` (clave de desarrollador, gratis y válida 24 horas). Nunca se guarda en el repo.
- **Fuente:** jugadores Challenger y Grandmaster de solo/dúo en KR, EUW, NA y LAN. Las tres rutas regionales (asia, europe, americas) se consultan en paralelo para triplicar el ritmo.
- **Partidas:** solo ranked (cola 420) del parche actual (`gameVersion`). Se toman unas 1.500.
- **Límites de la API:** respeta los de la clave de desarrollador (100 pedidos cada 2 minutos por región) y el `Retry-After` de los 429.
- **Por cada partida se lee el detalle y la línea de tiempo.** De cada jugador (campeón, rol `teamPosition`, victoria) se saca:
  - **Inicio:** las compras antes de los 90 segundos, descontando las deshechas.
  - **Primer ítem:** el primer ítem completo comprado (los mismos «completos» que ya usa el motor).
  - **Botas:** las primeras de nivel 2.
- **Salida:** `src/app/coach/builds.json`. Por campeón y rol: partidas jugadas y las 2 o 3 opciones más usadas de cada cosa, con cuántas veces salió y cuántas ganó. Va dentro de la app, así que funciona sin internet.
- **Mínimo de muestra:** un campeón con menos de 20 partidas en un rol usa sus datos de todos los roles; si tampoco llega, la sección no aparece.

### 2. Panel por fases
- **Inicio** (sin ítems todavía, o minuto < 1:30): los ítems iniciales más usados de tu campeón en tu rol (`position` de la API del juego).
- **Tu primer ítem** (sin ningún ítem completo): las 2 o 3 opciones más usadas, con su %. Si una de ellas además contrarresta al equipo enemigo, lleva el motivo del motor.
- **Considera** (desde el primer ítem completo): el motor actual.
- La línea de oro («Con tu oro… → …») sigue al primer ítem que se muestre.

### 3. Peligro relativo a ti
- Hoy cada enemigo pesa según su poder dividido por el poder total del equipo enemigo. Así siempre hay una amenaza que repartir, aunque todos vayan perdiendo.
- **Cambio:** cada enemigo pesa `su poder / (5 × tu poder)`.
  - Si todos van parejos contigo, el resultado es igual que hoy.
  - Si van detrás, sus amenazas bajan y el umbral las filtra: no se sugiere nada.
  - Si uno va por delante de ti, pesa más.
- La captura real de Bel'Veth se convierte en fixture, con los Riot ID anonimizados, para probar que el Ángel Guardián deja de salir cuando no hace falta.

### 4. Ajustes (ventana «Abrir»)
Se guardan en `config.json` en la carpeta de configuración de la app, igual que en Listo: idioma, opacidad y posición del panel.

- **Idioma** (es/en/pt): textos de la ventana, del panel, de la bandeja y de los motivos, más los nombres de ítems de Data Dragon (es_MX/en_US/pt_BR). El primer idioma sale del sistema, como en Listo.
  - El motor deja de devolver frases armadas: devuelve el tipo de amenaza, el campeón y su K/D/A, y la vista lo traduce.
- **Opacidad:** un deslizador del 30 % al 100 % que se aplica al panel al instante.
- **Mover panel:** un botón muestra el panel con un ejemplo, sin dejar pasar los clics, para poder arrastrarlo. Al soltarlo se guarda la posición. «Listo» lo devuelve a su estado normal.
  - Si la posición guardada queda fuera de la pantalla (porque cambiaste de monitor), vuelve a la posición por defecto.
  - El panel sigue sin tomar el foco mientras se mueve.

## Lo que queda al constructor
- Los nombres exactos de los textos y las claves de i18n, siguiendo `i18n.ts` de Listo.
- Ajustar los coeficientes de peligro con las capturas reales.

## Riesgos
- **Clave de 24 horas:** hay que renovarla para cada corrida del script.
- **Primeros días de un parche:** puede haber pocas partidas. El script avisa cuántas juntó por campeón.
- **Arrastrar sin foco:** que una ventana no enfocable se pueda arrastrar con `data-tauri-drag-region` hay que comprobarlo en Windows. Si falla, el modo mover vuelve el panel enfocable mientras dura.
