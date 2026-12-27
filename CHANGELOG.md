# Cambios

Lo que cambió en cada versión de Coach. Cada sección es el texto del release en GitHub: el workflow de releases la copia de aquí y falla si falta la de la versión que se publica.

## [0.1.7] - 2026-12-27

### Cambiado
- Lo que se compra y lo que se vende sale de tu partida. Coach cuenta la armadura, la resistencia mágica y la vida que ya tienes: con 300 de armadura, más armadura casi no ayuda. También cuenta quién te está matando, y lo dice: «Daño mágico: Viktor, Tahm Kench (Viktor te mató 5 veces)». Los porcentajes de Challenger y Grandmaster quedan solo para el inicio y el primer ítem.
- Cada cambio dice por qué: «Vende Punteras de Acero Revestidas y compra Fuerza de la Naturaleza. Tienes 301 de armadura y solo 112 de resistencia mágica».
- Con la build completa ya no pide vender un ítem solo porque en Challenger lo arman poco con tu campeón.
- Los avisos tienen su color: naranja y en negrita lo que vale solo ahora, celeste los tips. Ambos van antes de la «Win condition».
- Contra un equipo que casi no hace daño físico ya no sugiere armadura solo porque tu campeón la arme siempre, ni resistencia mágica en el caso contrario.

### Agregado
- **Cuándo volver a base:** si tu rival de línea está muerto y te alcanza para algo que valga la pena, si tienes poca vida y oro, o si ya puedes pagar el ítem entero. Si está muerto y te falta oro, te dice que te quedes y cuánto falta. En la jungla avisa cuando el jungla enemigo está muerto y, en cualquier rol, cuando hay tres enemigos muertos o más.
- **Botas al final:** con la build completa puede sugerir cambiarlas por un sexto ítem en top, jungla y soporte, si tu campeón pelea cuerpo a cuerpo y llega igual a las peleas. En mid nunca, porque mejoran con su misión, ni en bot, porque van en otra casilla.
- **Elixires:** con la build completa y oro de sobra, el de Hierro, Furia o Brujería según tu campeón.
- **Amuleto:** el Lente del Oráculo contra campeones que se ocultan o ponen trampas invisibles (Teemo, Shaco, Evelynn…) y para soporte y jungla; la Alteración de Visión Lejana para tiradores y magos.
- **Pociones:** en línea, cuando te falta vida y no llevas ninguna.

### Arreglado
- Ya no pide vender el ítem inicial sin oro para algo mejor: espera a que te alcance para una parte que valga al menos el doble.
- Al tirador le pedía unas botas que ya tenía: al completar su misión pasan a una casilla que el juego no muestra.
- Al soporte le recordaba comprar un Centinela de Control aunque ya lo llevara en la casilla de su misión.

## [0.1.6] - 2026-12-26

### Cambiado
- «Considera» va con la build que llevas, no solo con lo que más arma tu campeón. Mira qué ítems juntan los jugadores de tu clase: a un Yorick de letalidad ya no le pide la Fuerza de la Trinidad, sino ítems como Filo de la Noche o Rompebastiones, y dice con cuál de los tuyos va («Va con tu Cicloespada Voltaica»).
- Un enemigo fedeado cuenta siempre, aunque tú vayas muy por delante del resto: pesa al menos la mitad de todo su equipo.
- Si puntúan parecido, sugiere ítems contra amenazas distintas (daño físico y curación) antes que dos contra lo mismo.
- Los porcentajes dicen de qué son: «Elección general (62 % de partidas con Yorick)» es cuántas veces lo arman en Challenger y Grandmaster, no cuánto gana.

### Agregado
- La «Prioridad» de «Opciones» también vale en la partida, y puedes cambiarla mientras juegas: «Equilibrado» mezcla enemigo y build, «Hacer counter» pone todo contra el enemigo y «Tu principal» pone primero lo que va con tu build.
- **Inventario lleno:** dice qué soltar para comprar lo siguiente: usar una poción, vender el Doran, colocar el Centinela o vender el componente que no te sirve. Antes solo avisaba del Doran, desde el minuto 20 y con todo lo demás terminado.
- **Build completa:** dice qué ítem vender y cuál comprar en su lugar si te ayuda claramente más en esta partida, y cuánto oro te falta contando lo que devuelve la venta. Si ningún cambio vale la pena, también lo dice.
- «Ya lo estás armando»: si ya pagaste el 60 % o más de un ítem en componentes, va antes que el resto.

### Arreglado
- El tipo de daño de tu campeón sale de lo que de verdad arma: a Qiyana la tomaba por mágica, y a Locke, Gwen y Seraphine por físicos, hasta que compraban su primer ítem de daño.
- El aviso de inventario lleno podía pedirle a un soporte que vendiera su ítem de soporte (Oposición Celestial, Canción de Sangre…).

## [0.1.5] - 2026-12-23

### Cambiado
- L Coach ahora se llama Coach. Al actualizar, tu Champion pool y tus opciones pasan solos a Coach y la app anterior se quita. Si la tenías anclada a la barra de tareas, ancla Coach de nuevo.
- «Vincular con Coach» necesita la nueva versión de Listo: actualízalo también.

## [0.1.4] - 2026-12-14

### Arreglado
- Las Grebas de Armacero (las Grebas del Berserker mejoradas) cuentan como botas: el panel ya no pide Grebas del Berserker a quien ya las mejoró.
- Nunca sugiere un ítem que la tienda no te deja comprar por tener otro de su grupo: con la Fuerza de la Trinidad, el Guantelete del Hijo del Hielo; con el Último Suspiro, la Cuchilla Oscura. Un componente no bloquea lo que se arma con él (con Brillo, la Fuerza de la Trinidad sí).
- Los tres ítems de «Considera» se pueden tener juntos: ya no pide, por ejemplo, Cuchilla Oscura y Recordatorio Mortal a la vez.

## [0.1.3] - 2026-12-14

### Cambiado
- «Considera» pone el núcleo de tu campeón antes que lo defensivo: lo que arma en la mitad o más de sus partidas va justo después de las botas (Yone, Filo del Infinito; Bel'Veth, Matakrakens).
- Jak'Sho, Rukerno Kaénico y otros ítems que solo suman armadura o RM ya no se sugieren a quien los arma en menos de 1 de cada 10 partidas. A Yone le quitaban el lugar a su daño. Los de efecto puntual (antisanación, tenacidad, contra críticos o burst) siguen entrando cuando el enemigo los pide.

## [0.1.2] - 2026-12-14

### Agregado
- «Champion pool»: arrastra un campeón a otra posición para cambiar el orden, sin borrarlo y volver a ponerlo. Con el teclado, selecciónalo y usa ← y →.
- «Opciones»: «Restablecer» vuelve la opacidad, la posición del panel y la prioridad a sus valores de fábrica. Tu Champion pool y el idioma no cambian.

### Cambiado
- «Considera» va del 1 al 3, del ítem más importante al menos, y siempre muestra tres: lo que falta es lo que más arma tu campeón.
- Botas según tu campeón: primero las que más arma (Yone, Grebas del Berserker) o, si el enemigo pide otras que tu campeón también arma, esas. Ya no sugiere Punteras de Acero a quien casi nunca las arma.
- Hasta el minuto 14 los ítems apuntan a tu rival de línea; después, a todo el equipo enemigo.
- Contra 3 o más campeones con mucho control sugiere tenacidad (Botas de Mercurio, Al Filo de la Cordura…) y dice quiénes inmovilizan. Nunca dos ítems de tenacidad a la vez.
- Los ítems cambian menos: uno que ya se mostraba se queda en su lugar salvo que otro lo supere con claridad.
- Los motivos usan el género del campeón: «Jinx está fedeada», «Ahri es frágil: la matas más rápido».
- «Opciones» más ordenada: primero cómo funciona, después los ajustes (prioridad, idioma, opacidad y posición del panel, todos alineados) y al final Listo.
- El panel arranca con 50 % de opacidad; lo subes en «Opciones». Si ya la habías cambiado, se queda como la tenías.

### Arreglado
- «Traer mis campeones»: el aviso «No se pudo» ya no queda puesto después de que el pool se llena al abrir el cliente o al volver a intentar.

## [0.1.1] - 2026-12-13

### Arreglado
- El instalador descargado muestra el ícono de Coach en vez del genérico.

## [0.1.0] - 2026-12-13

Primera versión.

### Agregado
- Panel sobre el juego que sugiere hasta 3 ítems según lo que arma el enemigo, con su motivo y todos los enemigos que cuentan («Daño mágico: Morgana, Vladimir, Nunu y Willump»). Al empezar muestra tu inicio y tu primer ítem, sacados de estadísticas de partidas de alto elo.
- «Win condition» en el panel: quién lleva la partida en tu equipo y en el enemigo (el que va por delante, el que mejor escala o el que más oro lleva), con los objetivos que mató.
- «Tips» en el panel: avisos sobre lo que ya llevas (un ítem que tu campeón no arma, curación contra cortacuras, botas, inventario lleno, Centinela de Control).
- La línea de oro se pinta de dorado cuando te alcanza para un componente o para el ítem completo.
- El panel en partida cambia como mucho cada 10 segundos, para que alcances a leerlo; el oro va al día. Cambia al toque si compras o vendes algo, o si ya te alcanza para un ítem.
- El panel siempre sugiere ítems: si no hay nada que contrarrestar, muestra lo que más arma tu campeón.
- El tip de vender el ítem inicial (Doran) solo sale cuando todo lo demás está terminado: con un componente o unas botas básicas a medias, primero se termina ese.
- La línea de oro pide lo mismo que la tienda: descuenta todos los componentes que ya tienes, también los de los componentes, y cada uno una sola vez.
- En la selección de campeones, recomienda (no elige) el mejor de tu pool contra los rivales, qué banear y con qué aliados combina. Los motivos salen en español, inglés y portugués.
- «Champion pool»: hasta 10 campeones por línea. «Traer mis campeones» lo arma con la maestría de la cuenta abierta en el cliente (tus 10 más jugados en «Todos» y, en cada línea, los que juegas ahí); si el pool está vacío, se llena solo al abrir el cliente.
- «Opciones»: idioma (español por defecto), opacidad, mover el panel y la prioridad de la recomendación: equilibrado, hacer counter, sinergia con tu equipo o tu principal salvo counter.
- Listo podrá elegir lo que recomienda Coach con «Vincular con Coach», que llega en su próxima versión. En Coach no hay que activar nada.
- «¿Ya probaste Listo?» en «Opciones», con un botón «Descargar» que abre su página.
- Botón para buscar e instalar actualizaciones.
- Liviana: el panel y el motor no usan navegador interno (WebView), así que en partida la app ocupa unos 40 MB.
