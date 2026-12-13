# Diseño: motivos completos, win condition y tips

Aprobado por el usuario el 2026-12-10, después de una partida real con Bel'Veth (captura `capturas/1796874383`).

## Por qué

En esa partida, el panel dijo «Espada del Rey Arruinado: Morgana está fedeado y tiene mucha vida» cuando el tanque era Sion, y «Al Filo de la Cordura: Morgana pega con daño mágico» cuando Vladimir y Nunu también pegaban con daño mágico. El motivo nombraba a un solo enemigo, elegido multiplicando su amenaza por su K/D/A, así que el K/D/A pesaba más que la vida real. Como ese código lo comparten todos los ítems, el arreglo vale para cualquier campeón e ítem.

El usuario pidió además saber quién lleva la partida en cada equipo, avisos sobre lo que ya compró y que la línea de oro se note más cuando alcanza.

## Qué cambia

Así queda el panel:

```
CONSIDERA
[ícono] Al Filo de la Cordura
        Daño mágico: Morgana, Vladimir y Nunu
[ícono] Espada del Rey Arruinado
        Mucha vida: Sion y Garen
WIN CONDITION
Equipo: Akali 17/3 y Yone 13/3
Enemigo: Vladimir 7/10 (Escala mejor - 2 Dragones)
TIPS
Tienen 2 cortacuras: más curación te rinde menos
──────────────────────────────
Ya te alcanza para Al Filo de la Cordura   ← dorado brillante
```

### 1. Motivos con todos los que cuentan

- Se nombra a todos los enemigos que aportan esa amenaza, hasta 3, con la forma «Daño mágico: A, B y C».
- Si es uno solo, queda la frase de antes: «Fizz está fedeado y pega con daño mágico».
- **Vida, armadura y resistencia mágica:** se ordena por lo tanque que es cada uno, no por su K/D/A.
- **El resto de las amenazas:** se ordena por lo que se nota en el marcador, como antes.
- Jak'Sho no cambia.

### 2. Win condition

Siempre visible desde la fase de consejos, con una línea por equipo («Equipo» y «Enemigo», en singular; lo pidió el usuario).

- **Quién es, en este orden:**
  1. el que va por delante: 2 asesinatos más que muertes, o 2 objetivos sin ir negativo;
  2. si nadie va por delante, el que mejor escala (`SCALERS`), con «(Escala mejor)»;
  3. si tampoco, el de más poder (el mismo cálculo de oro en ítems y K/D/A que usa el motor).
- **Equipo:** con dos por delante y casi iguales, van los dos, el de más asesinatos primero.
  - Si soy yo, la línea dice «Tú eres la win condition»; si además hay otro, «Tú eres la win condition, con Akali 17/3».
- **Enemigo:** uno solo, sumando a su poder los objetivos que mató él mismo. Se muestran hasta dos tipos de objetivo.
  - Los objetivos salen de los eventos del juego (dragones, Barón, Heraldo, larvas, torres e inhibidores), los mismos que muestra el registro de muertes.
  - En mi equipo los objetivos no suman: unas torres no superan a una Akali 17/3.
- **Historial o MMR del jugador:** el usuario lo propuso como tercer criterio, pero queda fuera. El MMR no es público, y el historial pide una clave de producción de Riot con un servidor propio: la clave no puede ir dentro de la app.
- Los detalles van entre paréntesis, separados con « - » y con mayúscula inicial: «(Escala mejor - 2 Dragones)». El usuario pidió no usar «·» en ningún texto.
- Se escribe como observación, no como orden, por la política de Riot.

### 3. Tips

Solo aparecen cuando hay algo que decir, máximo dos, en este orden:

1. **Un ítem que no encaja con mi campeón:**
   - un ítem AP en un campeón AD, o al revés;
   - un ítem de tanque en un tirador, mago o asesino.

   Si mi campeón lo arma en las estadísticas del parche, no se avisa: Kai'Sa AP y Varus con daño mágico existen.
2. **Curación contra cortacuras:** llevo robo de vida u omnivampirismo y dos o más enemigos tienen cortacuras.
3. **Botas que no encajan con el daño enemigo:** Punteras de Acero cuando casi todo el daño es mágico, o Botas de Mercurio cuando casi todo es físico.
4. **Sin botas** desde el minuto 15. Cassiopeia no puede comprarlas, así que con ella no se avisa.
5. **Inventario lleno con un ítem inicial** (Doran, Sacrificar) desde el minuto 20, solo si todo lo demás está terminado: con un componente o unas botas básicas a medias, primero se termina ese (pedido del usuario).
6. **Sin Centinela de Control:** solo para jungla y soporte, desde el minuto 10.

### 4. Línea de oro

- **Sin oro suficiente:** texto gris.
- **Alcanza para un componente:** banda dorada oscura.
- **Alcanza para el ítem completo:** banda dorada brillante con texto oscuro.

No parpadea: en plena pelea distrae.

## Fuera de esta versión

- Ítems con la misma pasiva única fuera de `GROUPS`.
- Elixires.
- Avisar que hay mucho oro sin gastar: la línea de oro ya lo dice.
