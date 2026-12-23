# Cambios

Lo que cambió en cada versión de Coach. Cada sección es el texto del release en GitHub: el workflow de releases la copia de aquí y falla si falta la de la versión que se publica.

## [Sin publicar]

Al publicar, renombra esta sección a la versión nueva.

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
