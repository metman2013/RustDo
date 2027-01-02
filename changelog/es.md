# Novedades (español)

Traducción de CHANGELOG.md para la ventana «Novedades». Mismo formato, secciones
traducidas. Las versiones que falten aquí aparecen en inglés.

## 0.8.1 - 2027-01-02

### Correcciones
- Android: RustDo 0.8.0 se cerraba nada más abrirlo en Android 14 y posteriores si compartes una lista y tienes tu nombre puesto. Tus listas y tareas siguen ahí.

## 0.8.0 - 2027-01-02

### Novedades
- Listas de la compra: convierte cualquier lista desde su menú. Los artículos se ordenan por pasillo, llevan cantidad («Leche 2»), van a la cesta con un toque y vuelven desde Comprar otra vez.
- Semana: los próximos siete días de un vistazo, de todas las listas o de una. Arrastra una tarea a otro día o muévela desde su menú.
- Quién hace qué: cuántas tareas hizo cada persona esta semana, la pasada o en un mes. Toca la línea «Hechas esta semana».
- Fuera: marca hasta qué día está fuera alguien. Los turnos saltan a esa persona y puedes pasar sus tareas a otra.
- RustDo te avisa cuando alguien te da una tarea o cuando te toca, también cerrado (Android lo comprueba cada 15 minutos más o menos). Puedes desactivarlo en Configuración, en Recordatorios.
- Resumen de la mañana: un mensaje con lo que vence hoy, a la hora que elijas en Configuración, en Recordatorios.

### Mejoras
- Las listas compartidas y Sincronizar mis dispositivos se actualizan en uno o dos segundos mientras RustDo está abierto, en vez de hasta 30. Con tu propio RustDo Hub siguen siendo 30 segundos.
- El widget de Android y Home Assistant muestran las listas de la compra con cantidades y saltan a quien está fuera cuando una tarea pasa de turno.
- Actualiza todos tus dispositivos: las versiones anteriores a la 0.7.16 pueden perder los nuevos ajustes de las listas.

## 0.7.16 - 2026-12-31

### Novedades
- Plantillas de listas: guarda una lista como plantilla (clic derecho, o mantén pulsado en el móvil) y empieza copias nuevas con 📋 junto a + Nueva lista. Las tareas, subtareas, notas y personas se incluyen; las fechas no. Equipaje y Vienen invitados ya están listas para usar.

### Mejoras
- Preparación para nuevos tipos de listas: los ajustes de lista de un RustDo más nuevo se conservan al sincronizar o cambiar el nombre de una lista aquí. Actualiza todos tus dispositivos antes de la próxima gran versión.

## 0.7.15 - 2026-12-31

### Correcciones
- Sincronizar mis dispositivos: RustDo buscaba cambios cada 2 segundos mientras estaba abierto, en lugar de cada 30. Ahora espera como debe, lo que ahorra batería y datos. Tus propios cambios se siguen sincronizando en segundos.

## 0.7.14 - 2026-12-30

### Correcciones
- Móviles y tabletas Android: el teclado en pantalla ya no tapa lo que escribes. Las páginas, los diálogos, los menús y las notas adhesivas se mueven para que el campo de texto siga a la vista, también en horizontal.

## 0.7.13 - 2026-12-27

### Novedades
- Tareas de casa: oculta las tareas repetidas hasta que estén cerca de vencer. Toca 📅 y, en 🔁, elige cuántos días antes (solo para este dispositivo); cada tarea puede tener el suyo en sus detalles. El widget de Android también lo sigue.

### Mejoras
- Tareas de casa: el filtro por día es un pequeño botón 📅 junto a las personas, así caben más tareas en la pantalla del móvil.

### Correcciones
- Widget de Android: al marcar una tarea repetida con RustDo cerrado, ahora se respetan «Turnarse» y «Contar desde que se hace» y se anota quién la hizo, como en la app.

## 0.7.12 - 2026-12-27

### Mejoras
- Hogar: un botón «Unirse a un hogar…» y, bajo tu código, los pasos para la otra persona. Si el hogar está en tu propio RustDo Hub, también se muestra su dirección, porque necesita ambas cosas.
- Hogar: pásalo de tu propio RustDo Hub a Compartir de RustDo con un botón; sus listas van con él. Así a los demás les basta un enlace, y funciona fuera de casa.
- Al crear un hogar eliges dónde guardarlo, si usas tu propio RustDo Hub.

### Correcciones
- Hogar en un RustDo Hub anterior a 0.7.8: las listas nunca llegaban a los demás, sin ningún aviso. Ahora RustDo te dice que actualices el hub, y las listas llegan solas.
- Al pasar una lista a un código nuevo, los otros dispositivos ya no recuperan versiones antiguas de sus tareas.

## 0.7.11 - 2026-12-27

### Novedades
- Tareas de casa: muestra solo las tareas de un día, para que una lista larga no agobie. Elige Hoy, Mañana, un día de la semana, los próximos 7 días o Sin fecha junto a 📅. Es solo para este dispositivo: los demás conservan su propia vista.

### Correcciones
- Repetir en días concretos: los siete días caben en la pantalla del móvil (el sábado y el domingo quedaban cortados).

## 0.7.10 - 2026-12-27

### Correcciones
- Widget de Android: en Android 16 (teléfonos Pixel), el título cambia con la lista al pasar con ‹ y ›, y después de elegir qué muestra el widget.

## 0.7.9 - 2026-12-26

### Mejoras
- La ayuda es más fácil de encontrar: un botón ❓ arriba en el panel lateral, junto a Configuración.
- Widget de Android: botones ‹ y › más grandes.

### Correcciones
- Widget de Android: el título cambia con la lista al pasar con ‹ y ›, también en pantallas de inicio que mantenían el anterior.

## 0.7.8 - 2026-12-26

### Novedades
- Hogar: comparte varias listas con las personas con las que vives, y las listas nuevas (como la de la compra) les aparecen solas. Créalo en Configuración, en Compartir en familia, y envíales el código.
- Ayuda: guías breves de todo RustDo (primeros pasos, tareas de casa, repeticiones, compartir, widgets, copias de seguridad y más), con buscador. Abre Ayuda al final del panel lateral, en Configuración o con F1.
- Repetir: una tarea semanal puede repetirse en los días que elijas, como la colada cada lunes y jueves. Elige Semanal y toca los días en «Estos días» (también con «Cada 2 semanas»).
- Widget de Android: ‹ y › junto al título pasan por Mi día, Importante y tus listas, desde la pantalla de inicio.

### Correcciones
- Android: mantener pulsada la tecla de borrar del teclado en pantalla sigue borrando, en lugar de detenerse tras una letra.

## 0.7.7 - 2026-12-24

### Novedades
- Tareas de casa: una subtarea también puede tener varias personas: marca cada una en su menú 👤 Quién (se queda abierto mientras eliges). Con Turnarse, todas pasan juntas a las siguientes.

### Mejoras
- Tareas de casa: al marcar como hecha la tarea o subtarea de otra persona, el mérito es suyo («Hecho por Kim» y el recuento de Kim esta semana), no del móvil donde se marcó. Una tarea compartida cuenta para todas las personas asignadas; una tarea para cualquiera sigue contando para ti.

## 0.7.6 - 2026-12-24

### Novedades
- Tareas de casa: elige quién hace una tarea directamente desde su menú (clic derecho o mantener pulsado en el móvil): 👤 Quién, sin abrir sus detalles.
- Tareas de casa: asigna una tarea a varias personas, como «Sam y Alex». Aparece en «Mías» de cada una y, con Turnarse, cada vez todos pasan a la siguiente persona.
- Tareas de casa: las subtareas muestran a quién le toca después cuando la tarea se turna («👤 Alex 🔄 Sam»), y una subtarea puede quedarse con la misma persona: desmarca 🔄 Turnarse en su menú 👤 Quién.

### Correcciones
- Listas compartidas: cambiar el nombre de una lista compartida en un móvil mientras otra persona la convierte en lista de tareas de casa ya no lo deshace (se conservan ambos cambios).

## 0.7.5 - 2026-12-24

### Novedades
- Linux: RustDo ahora se actualiza con el Gestor de actualizaciones de Linux Mint y el Actualizador de software de Ubuntu (y con apt en Debian y Raspberry Pi OS). Instala el .deb una vez (desde ahora añade el repositorio de paquetes de RustDo) y las nuevas versiones llegan con tus demás actualizaciones.

### Mejoras
- Linux: el .deb indica las bibliotecas que RustDo necesita, así apt instala lo que falte.

### Correcciones
- Widget de Android: tras elegir una lista, el título del widget muestra su nombre (no «Mi día») y al tocarlo se abre esa lista en RustDo.

## 0.7.4 - 2026-12-23

### Correcciones
- Windows: si RustDo no puede usar la tarjeta gráfica, ahora sí prueba OpenGL a continuación (antes probaba dos veces lo mismo) y luego el dibujado por software de Windows, que funciona en máquinas virtuales y por Escritorio remoto sin gráficos 3D.
- Windows: pon RUSTDO_RENDERER en gpu, opengl o software (o abre RustDo con --software) para elegir cómo dibuja. El registro indica ahora la forma usada, y el mensaje cuando nada funciona explica qué hacer en una máquina virtual.

## 0.7.3 - 2026-12-23

### Correcciones
- Windows: RustDo vuelve a abrirse en máquinas virtuales, por Escritorio remoto (por ejemplo FreeRDP) y en PC sin controlador gráfico. Ahora usa el dibujado por software de Windows en vez de detenerse con «no suitable adapter found», y si la forma en que se abrió la última vez deja de funcionar, prueba la otra.

## 0.7.2 - 2026-12-23

### Mejoras
- Accesibilidad: el texto, los enlaces y los botones se leen mejor, con un contraste que cumple WCAG AA en el tema claro y en el oscuro.
- Accesibilidad: Configuración › Apariencia › Tamaño del texto lo agranda todo, hasta el 200 %, en todas las plataformas (también Android).
- Accesibilidad: los lectores de pantalla en Windows y Linux (Narrador, NVDA, Orca) ahora oyen nombres para las tareas, sus casillas y estrellas, las subtareas y los botones de icono como ✖ Cerrar, en vez de símbolos. La app web puede leer en voz alta cada botón al que pasas con Tab (Configuración › Apariencia › Leer en voz alta).
- Sitio web: una declaración de accesibilidad (rustdo.app/accessibility.html, también en Configuración › Acerca de), y el sitio se puede ampliar.

## 0.7.1 - 2026-12-23

### Mejoras
- Las subtareas de una lista de tareas de casa también se pueden asignar a alguien: haz clic en el 👤 junto a una subtarea en los detalles (o clic derecho en la lista › 👤 Quién). Las subtareas marcadas dicen quién las hizo y cuentan en el 🏆 de la semana, Mías también muestra tareas con una subtarea tuya, y con 🔄 Turnarse cada subtarea pasa a la siguiente persona. Todos los que comparten la lista necesitan la 0.7.1.

## 0.7.0 - 2026-12-22

### Novedades
- Tareas de casa: haz clic derecho en una lista (o mantenla pulsada) y elige Usar como tareas de casa. Cada tarea se puede asignar a alguien (👤 Quién, en sus detalles), muestra cuándo y quién la hizo por última vez, y Todos / Mías / un nombre arriba elige de quién ves las tareas.
- Turnarse (🔄): cuando se hace una tarea que se repite, la próxima vez le toca a la siguiente persona, como sacar la basura una semana cada uno.
- Repetir desde que se hace: una tarea que se repite puede contar desde el día en que la hiciste en vez de su fecha de vencimiento (aspiraste el viernes, cada 3 días: vence otra vez el lunes).
- Una lista de tareas de casa cuenta quién hizo cuántas esta semana (🏆), y las tareas vencidas se destacan en rojo.
- Configuración: Tu nombre en las tareas de casa. Todos los que comparten una lista de tareas de casa necesitan RustDo 0.7.0 o posterior, para que no se pierdan los nombres ni los turnos.

## 0.6.10 - 2026-12-20

### Mejoras
- Teléfonos: en una lista, Ordenar es ahora un pequeño botón ↕, así que el botón 📌 Fijar de al lado ya no queda oculto debajo.
- Android: preparación para una futura publicación en Google Play. Nada cambia para la app de GitHub, que sigue actualizándose sola.

## 0.6.9 - 2026-12-16

### Novedades
- Los emojis ahora se ven como en tus otras apps: en color, con los emojis de tu dispositivo (de Windows o Android), incluidos los más nuevos, banderas, tonos de piel y familias. Antes RustDo tenía su propio conjunto pequeño en blanco y negro, así que muchos emojis aparecían como cuadros vacíos.
- Windows: 😀 junto a «Añadir una tarea» y 😀 Emoji… al hacer clic derecho en cualquier cuadro de texto abren el panel de emojis de Windows (Win + . también funciona).
- Android: teclados como Gboard ahora muestran su tecla de emojis al escribir en RustDo.

## 0.6.8 - 2026-12-12

### Novedades
- Las subtareas se pueden ordenar: arrastra una por su asa ☰, en la lista o en el panel de detalles, o haz clic derecho (mantén pulsado en el teléfono) y elige Subir o Bajar.
- Edita una subtarea directamente en la lista: haz clic (o toca) en su texto, cámbialo y pulsa Intro o haz clic fuera; Esc lo deshace. Para marcarla ahora se usa el círculo, y el menú del clic derecho también tiene Editar y Eliminar subtarea.

## 0.6.7 - 2026-12-06

### Novedades
- Comparte una nota rápida con alguien: 👥 Compartir… en el menú 🎨 de la nota te da un código y un enlace. La otra persona abre el enlace (o se une a una lista compartida con el código) y obtiene su propia copia; los cambios en el texto, la lista de verificación y los colores aparecen para los dos. Cifrado de extremo a extremo, como las listas compartidas. Las notas compartidas muestran 👥 y tienen su propio filtro 👥 Compartidas, y su propio encabezado al agrupar.
- Notas rápidas: ✔ Tarea o lista en el menú 🎨 convierte una nota en una tarea (una lista de verificación pasa a ser sus subtareas) o en una lista con el nombre de la primera línea, con una tarea por cada otra línea o elemento. Copiar como tarea o Copiar como lista hace lo mismo y conserva la nota.
- Notas rápidas en pantallas anchas: ☰ Agrupar por sección (junto a los filtros) muestra tus notas bajo 📍 Fijadas, cada sección y Otras notas, como en el teléfono. Desactívalo para recuperar tu propia disposición. Los filtros aparecen ahora en cuanto tienes una sección o una nota fijada, con Otras notas para las notas sin sección.

### Correcciones
- Android: el teclado ahora muestra sugerencias de palabras, corrige automáticamente y permite escribir deslizando en los cuadros de texto de RustDo. Antes RustDo recibía la escritura tecla a tecla, así que el teclado no podía ver las palabras.

## 0.6.6 - 2026-12-06

### Correcciones
- Android: desplazarse dentro de una nota rápida larga ahora es fluido. Arrastra el texto de la nota para desplazarla (antes empezaba a seleccionar texto y saltaba); toca para escribir donde tocaste.
- Eliminar una nota rápida: Eliminar y Cancelar aparecen ahora en la barra superior de la nota, justo donde hiciste clic en 🗑 (o el menú), en vez de al otro lado de la nota. Un doble clic rápido en 🗑 solo pregunta, no elimina.

## 0.6.5 - 2026-12-05

### Novedades
- Android: RustDo ahora puede actualizarse solo (el APK de GitHub). Cuando sale una nueva versión, la descarga y la instala cuando sales de la aplicación, para que esté al día la próxima vez que la abras. O toca Instalar ahora en el aviso.
- La primera vez, Android te pide permitir que RustDo instale aplicaciones, y una vez que confirmes la actualización. Después (Android 12 y posteriores), las actualizaciones se instalan sin preguntar. Desactívalo en Configuración › Acerca de › Instalar actualizaciones automáticamente.
- Cada descarga se comprueba con la suma de verificación que publica GitHub, y Android solo la acepta si está firmada igual que tu aplicación. La versión de Google Play no hace esto: la actualiza Google Play.

## 0.6.4 - 2026-12-05

### Novedades
- Busca en tus notas rápidas: la página de notas rápidas tiene un cuadro de búsqueda (Ctrl+F allí). Encuentra notas por su texto, elementos de lista o sección, muestra solo esas (una al lado de otra en una pared ancha; tu orden vuelve al borrar la búsqueda) y también busca en el Archivo.
- La búsqueda de la parte superior de la barra lateral ahora también encuentra notas rápidas: aparecen bajo las tareas, con la línea que coincide. Haz clic en una para abrirla en la página de notas rápidas.
- Listas ancladas: arrastra una tarea hacia arriba o abajo en la tarjeta (en la pared o en el escritorio) para reordenar la lista. La lista pasa a «Mi orden», como al arrastrar en la lista de tareas.
- Las notas y listas ancladas del escritorio pueden ser transparentes: ⚙ (o 🎨) › Transparencia deja ver el escritorio a través del papel, y el texto sigue opaco.
- Clic derecho (o pulsación larga) en cualquier cuadro de texto: Cortar, Copiar, Pegar y Seleccionar todo.

## 0.6.3 - 2026-12-04

### Novedades
- Al desactivar, ahora también puedes borrar tus datos del servicio. Configuración › Sincronizar mis dispositivos › Desactivar… tiene una casilla para borrar también todo de Compartir de RustDo (o de tu hub). Compartir lista › Dejar de sincronizar en este dispositivo… tiene otra para borrar la lista para todos sus miembros. Tus tareas y notas siempre se quedan en tu dispositivo.
- La política de privacidad está enlazada al final de la barra lateral, en Configuración › Acerca de y en las ventanas Compartir lista y Activar sincronización, en todas las plataformas.
- La versión web muestra un pequeño recuadro «RustDo también es una app» con descargas para Windows (Microsoft Store o .exe), Android y Linux. Ciérralo y no vuelve.
- Un botón «Informar de un error o idea» bajo el de Discord abre GitHub Issues, para errores y peticiones.

### Mejoras
- El botón de Discord ahora dice simplemente «¡Únete al Discord de RustDo!».
- La política de privacidad explica más claramente qué guarda Compartir de RustDo, dónde, durante cuánto tiempo y cómo borrarlo.

## 0.6.2 - 2026-12-04

### Novedades
- Códigos QR: el código de una lista compartida y tu clave de sincronización se pueden mostrar como código QR (Compartir lista, o Configuración › Sincronizar mis dispositivos › Clave de sincronización). Escanéalo con la cámara de un teléfono y RustDo se abre con el código ya puesto, sin teclear 24 caracteres.
- Código nuevo: si el código o el enlace de una lista compartida llegó a quien no debía, Compartir lista › Código nuevo crea otro y el antiguo deja de funcionar para todos. Configuración › Sincronizar mis dispositivos › Clave de sincronización nueva hace lo mismo con tu clave, por ejemplo si perdiste un dispositivo.
- Android: los enlaces de RustDo (rustdo.app/join y rustdo.app/sync) se abren en la app si está instalada, en lugar del navegador.

### Mejoras
- RustDo busca cambios de tus otros dispositivos cada 2 minutos mientras su ventana está en segundo plano (cada 30 segundos mientras la usas), y al momento cuando vuelves a ella. Tus propios cambios siguen saliendo en segundos.

## 0.6.1 - 2026-12-04

### Novedades
- Sincronizar mis dispositivos también funciona con Compartir de RustDo: sin hub que mantener. Activa la sincronización en Configuración y elige Compartir de RustDo (es la opción predeterminada). Tus listas, tareas, notas rápidas, ajustes e imágenes de fondo se cifran de extremo a extremo con tu clave de sincronización antes de salir del dispositivo; RustDo no puede leerlos.
- ¿Ya sincronizas con tu propio hub? Configuración › Sincronizar mis dispositivos › Pasar a Compartir de RustDo te da una clave de sincronización nueva y cifrada para tus otros dispositivos. O sigue usando tu hub: sigue siendo una opción.
- Home Assistant: también se conecta a Compartir de RustDo (la dirección ya viene puesta), con tu clave de sincronización de 24 caracteres.

### Correcciones
- Teléfonos (Android y web): los diálogos con un título largo, como Cómo funcionan la sincronización y el uso compartido, se salían por ambos lados de la pantalla.

### Mejoras
- Cómo funcionan la sincronización y el uso compartido explica primero Compartir de RustDo, y tu propio hub como opción para tenerlo todo en casa.

## 0.6.0 - 2026-12-04

### Novedades
- Compartir de RustDo: comparte una lista con familia y amigos sin tener que mantener nada tú. Elige Compartir lista y envía el código o el enlace que recibes; funciona en cualquier lugar, no solo en el wifi de casa. Es gratis.
- Las listas compartidas están cifradas de extremo a extremo: se cierran en tus dispositivos antes de enviarse, y el código es la llave. Compartir de RustDo (y un RustDo Hub 0.6 o posterior) no puede leer el nombre de una lista ni sus tareas.
- Únete a una lista escribiendo su código o pegando su enlace. Un enlace abre la app web con el código ya puesto.
- Las listas que ya compartes con tu propio hub pueden pasar a Compartir de RustDo (Compartir lista › Pasar a Compartir de RustDo) o quedarse donde están.
- Home Assistant: también lee y cambia listas compartidas cifradas.

### Mejoras
- Tu propio RustDo Hub sigue ahí: elige Mi propio RustDo Hub al compartir. Las listas compartidas antes conservan sus códigos y siguen sincronizándose como siempre, también con quien aún no ha actualizado. Quien tenga un RustDo más antiguo no puede unirse a una lista cifrada nueva: pídele que actualice.

## 0.5.8 - 2026-12-01

### Novedades
- Mueve una tarea a otra lista: haz clic derecho en ella (o mantenla pulsada en el teléfono) y elige Mover a la lista. En el ordenador también puedes arrastrar una tarea a una lista de la barra lateral. Queda arriba de esa lista, y Deshacer la devuelve.

## 0.5.7 - 2026-11-30

### Correcciones
- Windows y Linux: las notas rápidas se abrían solas en el escritorio, a veces todas a la vez, lo que podía ralentizar el equipo. Ahora todas las notas se quitan del escritorio una vez; a partir de ahora solo aparecen las que pongas ahí con 🖥.
- Tras cerrar ventanas de notas, hacer clic en 🖥 en otra nota podía volver a abrir todas las cerradas. La ventana principal de RustDo y su ayudante en segundo plano ahora combinan sus cambios en lugar de sobrescribirlos.
- Tras una actualización, un ayudante en segundo plano que siga funcionando con la versión anterior se reinicia, para que no siga mostrando las notas a la manera antigua.

## 0.5.6 - 2026-11-29

### Novedades
- Windows y Linux: tus notas rápidas viven ahora en un muro en la ventana de RustDo, como en la app web, con plegado, secciones y notas fijadas. Para tener una nota en tu escritorio como ventana propia, haz clic en su 🖥; otro clic (o cerrar la ventana) la quita. Las notas nunca van al escritorio por sí solas: ni las nuevas, ni las importadas, ni las de tus otros dispositivos. Las notas que estaban en tu escritorio siguen ahí, donde estaban.
- Notas rápidas › Más › Quitar todas del escritorio cierra todas las ventanas de notas a la vez.

### Correcciones
- En el muro, el botón de borrar de una nota (u otro botón) a veces necesitaba un segundo clic o actuaba sobre la nota de al lado.
- Una nota nueva en el muro podía quedar debajo de las notas fijadas. La nota que acabas de crear o de tocar queda ahora siempre encima.

## 0.5.5 - 2026-11-29

### Novedades
- Android, web y Linux: Importar de Microsoft Sticky Notes (Notas rápidas › Más). Sticky Notes guarda sus notas en un PC con Windows, así que una breve guía explica las dos formas: importar en RustDo en ese PC y dejar que Sincronizar mis dispositivos las traiga, o copiar su archivo de notas (plum.sqlite) a este dispositivo y elegirlo.
- Pliega notas también en el muro (la app web y el muro en la ventana de RustDo): la flecha a la izquierda de la barra superior de una nota, o un doble clic en la barra, la pliega hasta su primera línea. También funciona con las listas fijadas.

### Correcciones
- Tras importar en el muro, el mensaje ya no te pide mostrar notas que ya se ven.

## 0.5.4 - 2026-11-29

### Novedades
- Windows y Linux: elige dónde viven las notas rápidas (Configuración › Apariencia › Notas rápidas): en el escritorio, cada una en su ventana, o en un muro dentro de la ventana de RustDo, como en la aplicación web.
- Pliega una ventana de nota rápida o de lista fijada hasta su barra de título con la flecha a la izquierda de su barra de título (o con doble clic en la barra de título); la flecha la vuelve a abrir. En el teléfono y en la web, toca un encabezado como 📍 Fijadas o una sección para plegar sus notas.
- Importar de Microsoft Sticky Notes ahora empieza con una guía breve: cómo asegurarte de que tus notas están en el PC, si se encontró Sticky Notes, importar desde otro PC y qué se trae.

### Correcciones
- Windows: una nota rápida nueva creada en la ventana de RustDo se abría detrás de ella. Ahora pasa al frente, lista para escribir.
- Las notas creadas en tus otros dispositivos ya no se abren todas a la vez como ventanas: cuando llegan muchas juntas (como una importación de Google Keep en tu teléfono), se quedan ocultas y RustDo te dice cuántas llegaron. Desactiva «Abrir las notas creadas en mis otros dispositivos» para que todas queden ocultas.

## 0.5.3 - 2026-11-29

### Mejoras
- Teléfonos y tabletas (aplicación Android y aplicación web): al deslizar rápido, la lista sigue desplazándose y frena poco a poco, en lugar de pararse en cuanto levantas el dedo. Las listas largas y la columna de notas rápidas se recorren mucho más rápido.

## 0.5.2 - 2026-11-28

### Novedades
- Android: importa también tus notas de Google Keep (Notas rápidas › Más › Importar de Google Keep). Elige el zip de Takeout en el selector de archivos de Android; no hace falta descomprimirlo.
- Android: Restaurar desde copia de seguridad… elige el archivo con el selector de archivos de Android (pegar una copia sigue funcionando), y en la importación de Microsoft To Do también se puede elegir un archivo de exportación.

## 0.5.1 - 2026-11-28

### Novedades
- Android: Configuración › Acerca de › Copiar información de diagnóstico, con el registro reciente de RustDo (también de antes de su último cierre), para enviarlo con un informe de error.

### Correcciones
- Android: Configuración › Recordatorios estaba vacío. Ahora tiene «Avisarme de los recordatorios» e indica cuándo Android no permite las notificaciones de RustDo o las horas exactas de los recordatorios, con un botón para permitirlas.
- Android: justo después de actualizar a 0.5.0, RustDo podía quedarse en la pantalla de inicio hasta forzar su cierre. Ahora RustDo hace menos al abrirse: pide permiso para notificar la primera vez que pones un recordatorio (o desde Configuración › Recordatorios), y el widget y los recordatorios se ponen al día en segundo plano. Si vuelve a pasar, fuerza el cierre de RustDo, ábrelo y envía la información de diagnóstico (Configuración › Acerca de).

## 0.5.0 - 2026-11-28

### Novedades
- Listas fijadas: 📌 en la cabecera de una lista (o Fijar lista con clic derecho) muestra la lista como una tarjeta. En Windows y Linux es su propia ventanita en el escritorio; en la web y en Android está en tu muro de notas rápidas. Marca, destaca y agrega tareas ahí mismo.
- Notas rápidas: secciones (Compras, Tecnología, …), fijar una nota arriba y filtrar por sección. Las notas pueden ser listas de control, y puedes convertir una nota en tarea o una tarea en nota. Archiva las notas que ya no necesitas y recupéralas después.
- Importa tus notas de Google Keep desde una exportación de Google Takeout (Notas rápidas › Más › Importar de Google Keep). Se traen las listas de control, los colores, las notas fijadas, las etiquetas y las notas archivadas.
- Windows: importa las notas de Microsoft Sticky Notes de tu PC (Notas rápidas › Más).
- Desliza en teléfonos y tabletas: desliza una tarea a la derecha para completarla o a la izquierda para eliminarla, y desliza una nota para archivarla. Cada deslizamiento se puede deshacer.
- La configuración se abre como un panel junto a tus tareas, con pestañas: Apariencia, Recordatorios, Sincronizar y compartir, Copias de seguridad y Acerca de.
- La aplicación web también puede compartir listas con tu familia (allí el hub necesita una dirección https://).
- Home Assistant: tus listas de RustDo como listas de tareas de Home Assistant, para paneles, voz y automatizaciones. Instala la integración RustDo con HACS (ver docs/home-assistant.md).
- Android: un widget para la pantalla de inicio con Mi día, Importante o una de tus listas, para marcar tareas sin abrir RustDo.
- Android: los recordatorios llegan como notificaciones aunque RustDo esté cerrado.

### Mejoras
- Android: las imágenes se eligen con el selector de fotos de Android, así que RustDo ya no pide acceso a tus fotos.
- Android: preparado para Android 16 y para Google Play.

## 0.4.15 - 2026-11-28

### Novedades
- Repetir cada 2 semanas, o con cualquier otro intervalo: cada 14 días, cada 3 meses, cada 2 años. Elige «Cada 2 semanas» en Repetir, o Diariamente, Semanalmente, Mensualmente o Anualmente y ajusta el número en «Cada [N]» debajo. La tarea muestra «🔁 Cada 2 semanas».
- La importación de Microsoft To Do conserva estos intervalos (antes, una tarea de cada 2 semanas llegaba como semanal).
- En un dispositivo con una versión anterior de RustDo, estas tareas se repiten con el intervalo simple (semanal, mensual, …) hasta que se actualice.

## 0.4.14 - 2026-11-28

### Correcciones
- Android: en diálogos como Activar la sincronización, el teclado seguía abriéndose y cerrándose sin parar. Al abrirse el teclado, el diálogo se reconstruía para poder desplazarse, lo que deseleccionaba el campo y volvía a cerrar el teclado. Ahora los diálogos solo suben por encima del teclado y el campo sigue seleccionado. Lo mismo podía pasar con «+ Nueva lista» en una tableta en horizontal.

## 0.4.13 - 2026-11-28

### Correcciones
- App de Android y app web en teléfonos y tabletas: al escribir en un campo bajo en la pantalla («+ Nueva lista», los cuadros de sincronizar y compartir), el teclado se abría y cerraba sin parar y la página saltaba. El teclado tapaba el campo, lo que lo cerraba, lo que destapaba el campo, lo que lo volvía a abrir. Ahora el teclado sigue abierto mientras hay un campo seleccionado, y el campo sube por encima del teclado.
- Android: la página ya no sigue las medidas de la altura del teclado que alternan entre dos valores mientras aparece.

## 0.4.12 - 2026-11-28

### Correcciones
- Teléfonos Android: desde la 0.4.11, ventanas como Novedades quedaban apretadas contra el borde y sin el botón Cerrar, porque la barra de navegación se tomaba por el teclado. Vuelven a verse como antes, y siguen subiendo por encima del teclado cuando está abierto.

## 0.4.11 - 2026-11-28

### Correcciones
- Tabletas y teléfonos: el teclado en pantalla podía tapar el cuadro en el que escribías (por ejemplo al activar la sincronización). Ahora los diálogos se colocan en el espacio sobre el teclado y se desplazan ahí, y la app web se ajusta por encima del teclado en lugar de quedar detrás.
- Tabletas en horizontal (app de Android y app web): el menú no se podía desplazar hasta Nueva lista, Importar, Notas adhesivas y el final del menú. En pantallas bajas ahora se desplaza todo el menú.

## 0.4.10 - 2026-11-28

### Correcciones
- Android: copiar no llegaba al portapapeles del teléfono, así que una clave de sincronización, un código para compartir, una lista o una copia de seguridad copiados no se podían pegar en otras apps. Ahora cada botón Copiar usa el portapapeles de Android y muestra «✔ Copiado» un momento.
- Los campos de dirección del hub, clave de sincronización y código para compartir tienen un botón 📋 Pegar, y Pegar con clic derecho (o manteniendo pulsado), en Windows, Linux, Android y la web, para meter directamente una clave copiada en otro lugar.

## 0.4.9 - 2026-11-28

### Mejoras
- Teléfonos: ordena las notas adhesivas a tu manera arrastrando el asa ☰ de cada nota. El orden se sincroniza con tus otros teléfonos (en pantallas más anchas las notas se siguen colocando libremente en el tablón).
- Mientras arrastras una tarea o nota cerca del borde superior o inferior de la pantalla, la lista se desplaza, para llevarla a cualquier punto de una lista larga.
- Windows y Linux: el icono de RustDo en la bandeja aparece siempre que RustDo funciona en segundo plano, también cuando solo está para los recordatorios. Su menú tiene «Cerrar RustDo por completo», que también cierra la ventana.
- Windows: Configuración › Segundo plano tiene «Recordarme también con RustDo cerrado». Desactívalo junto con las notas adhesivas en segundo plano y al cerrar RustDo se cierra por completo.
- La primera vez que cierras la ventana mientras RustDo sigue en la bandeja, te lo indica, con un botón para cerrarlo por completo. Configuración › Segundo plano también tiene «Cerrar RustDo por completo».
- Versión de Microsoft Store: con la ventana cerrada, RustDo instala solo una actualización pendiente de la Store y vuelve a iniciarse, en lugar de retenerla mientras está en la bandeja.
- El asa ☰ para arrastrar tareas aparece ahora en teléfonos y tabletas con cualquier orden; al mover una tarea, la lista pasa sola a «Mi orden».
- Al añadir una tarea, su cuadro «Añadir una subtarea» se abre justo debajo (no arriba de la lista). Si añades otra tarea, el cuadro pasa a esa; ✖ lo cierra.

### Correcciones
- La página de una lista muestra ahora el mismo icono que en el menú (🏠 para Tareas, 👥 para listas compartidas, 📋 para tus listas, 📚 para Todas) en lugar de ☰, que parecía el botón del menú.
- Teléfonos y tabletas: arrastrar hacia abajo una tarea por su asa ☰ al principio de la lista activaba «tirar para actualizar» en lugar de mover la tarea.

## 0.4.8 - 2026-11-27

### Correcciones
- La página de notas adhesivas ahora empieza como las demás: ☰ (en teléfonos), el título, y luego «+ Nueva nota» y un menú «Más» (copia de seguridad, restaurar, ordenar), todo en una línea.
- Teléfonos y tabletas: ahora las tareas se pueden arrastrar a tu propio orden. En «Mi orden», cada tarea tiene un asa ☰: arrástrala hacia arriba o hacia abajo (arrastrar en otro punto de la tarea sigue desplazando la lista).
- Teléfonos y tabletas: las listas también se pueden reordenar arrastrando el asa ☰ de cada lista en el menú.
- Las notas adhesivas tienen en teléfonos y tabletas una esquina más grande para cambiar su tamaño con el dedo.

## 0.4.7 - 2026-11-27

### Novedades
- Ordena las tareas a tu manera: arrastra una tarea hacia arriba o hacia abajo (o clic derecho o mantener pulsada › Subir, Bajar, Mover al principio). El orden cambia al nuevo «Mi orden», que se sincroniza con tus otros dispositivos y con las listas compartidas.
- Las notas adhesivas tienen en teléfonos y tabletas botones + / 🎨 / 🗑 más grandes y fáciles de tocar.
- RustDo para Linux en ARM64 (escritorios Raspberry Pi, portátiles ARM): .deb, .rpm, AppImage y .tar.gz.
- RustDo Hub para Linux sin Docker: descargas listas para PC (x86_64) y Raspberry Pi (arm64), y un script de instalación que configura el hub como servicio que arranca con el ordenador.
- RustDo para Linux ahora también viene como .rpm (Fedora, openSUSE) y como .tar.gz para cualquier distribución, con un script de instalación que añade RustDo al menú de aplicaciones.
- Configuración paso a paso de RustDo Hub en un NAS Synology (Container Manager), en la guía del hub y en «Cómo funcionan la sincronización y el uso compartido» de RustDo.

### Correcciones
- App web en teléfonos y tabletas Android: las letras podían verse irregulares, algunas cortadas o desplazadas (el chip gráfico dibujaba el texto con poca precisión). Ahora el texto se dibuja con precisión completa y se ve tan nítido como en la app de Android.
- Android: en Configuración › Fondo faltaba el botón «+ Imagen…», así que no se podían usar fotos propias. Ya está, y abre el selector de fotos de RustDo.
- El texto se lee mejor sobre las imágenes de fondo: las fechas, las indicaciones y otros textos tenues ya no se confunden con la imagen, tanto en el tema oscuro como en el claro.

## 0.4.6 - 2026-11-27

### Novedades
- Imágenes de fondo: elige una para toda la app en Configuración › Fondo y dale a cada lista la suya (clic derecho o mantener pulsada la lista › Fondo…). Elige entre los fondos incluidos o tu propia imagen (en Android, RustDo muestra tus fotos cuando lo permites). «Oscurecer el fondo» mantiene las tareas fáciles de leer.
- Los fondos se sincronizan con Sincronizar mis dispositivos, también tus propias imágenes: una imagen elegida en el PC aparece también en el teléfono. (Tu RustDo Hub necesita la versión 0.4.6 o posterior para llevar imágenes.)
- Las notas adhesivas también pueden tener una imagen: abre el menú 🎨 de una nota › Imagen y elige una incluida o una tuya. El color de la nota la tiñe para que el texto se lea bien.
- Obtener RustDo (en el menú ⚙) muestra todas las formas de conseguir RustDo: Microsoft Store, el instalador de Windows, Android, Linux, la app web y el Hub.
- Un botón «Únete a la comunidad de RustDo en Discord» al final de las listas, para ideas, errores y ayuda.
- RustDo Hub puede funcionar como app de Home Assistant: en la tienda de apps de Home Assistant, añade el repositorio de RustDo e instala RustDo Hub. Más en la guía del hub.

### Correcciones
- App web en teléfonos y tabletas: en algunas pantallas las letras se veían comprimidas. «Texto nítido» (activado por defecto, en el menú ⚙) ahora funciona también ahí, como en la app de Android.
- La imagen de Docker de RustDo Hub ahora funciona cuando su carpeta de datos pertenece a root (habitual en NAS y en Home Assistant).

## 0.4.5 - 2026-11-26

### Correcciones
- Android: después de ocultar el teclado en pantalla (con su tecla de ocultar, el gesto Atrás o al cambiar de aplicación), tocar un campo de texto no lo volvía a mostrar. Ahora tocar un campo siempre abre el teclado, y vuelve a aparecer al regresar a RustDo.
- «Añadir una tarea» muestra un botón Añadir en cuanto escribes, para guardar una tarea sin la tecla Intro del teclado.

## 0.4.4 - 2026-11-26

### Novedades
- Mostrar lista: una página grande y fácil de leer con las tareas de una lista y sus notas, por ejemplo una lista de medicamentos para enseñar a tu médico. Cópiala como texto para pegarla en un correo o un mensaje o, en un ordenador, imprímela o guárdala como PDF. Está junto al nombre de la lista o al hacer clic derecho (mantener pulsada) en una lista.

### Mejoras
- Teléfonos: un botón Atrás claro (una flecha en un botón redondeado) sustituye al pequeño «<» en el menú, la configuración, los detalles de la tarea y las notas rápidas.
- Android: el botón y el gesto Atrás ya funcionan en RustDo. Atrás cierra lo que esté abierto, vuelve a la lista y a Mi día, y desde Mi día sale de la aplicación.
- Reordena tus listas: arrastra una lista hacia arriba o hacia abajo en el menú o, en el teléfono, mantenla pulsada y elige Subir o Bajar. El nuevo orden se sincroniza con tus otros dispositivos.
- Las instalaciones nuevas en alemán, español o francés empiezan con el reloj de 24 horas, y el nombre de la lista predeterminada cambia cuando cambias de idioma.
- «Novedades» aparece ahora en tu idioma (alemán, español o francés).
- RustDo Hub guarda cada día una copia de sus datos (los últimos 14 días) en una carpeta backups junto a hub.json.

## 0.4.3 - 2026-11-26

### Novedades
- RustDo ahora también habla español y francés: Configuración › Idioma ofrece Español y Français junto a English y Deutsch, y Automático los elige cuando tu dispositivo los usa. Las fechas también se muestran al estilo local, como «Miércoles, 25 de noviembre» y «Mercredi 25 novembre».

## 0.4.2 - 2026-11-25

### Novedades
- Importa directamente desde Microsoft To Do: elige Importar de To Do en el menú y luego Iniciar sesión con Microsoft. RustDo lee todas tus listas, tareas, pasos, notas, fechas de vencimiento y recordatorios y te muestra lo que va a importar. Solo lee tus datos de To Do y nunca los cambia. Funciona en Windows, Linux, Android y la aplicación web, con cuentas personales y cuentas profesionales o educativas de Microsoft.
- Android ya puede importar desde Microsoft To Do (iniciando sesión).

### Correcciones
- Alemán: algunos mensajes largos que aún aparecían en inglés ahora están traducidos.

## 0.4.1 - 2026-11-25

### Novedades
- RustDo habla alemán: Configuración › Idioma ofrece Automático, English y Deutsch. Automático sigue el idioma de tu dispositivo.
- La compatibilidad con idiomas ya está integrada, para que puedan llegar más idiomas.

## 0.4.0 - 2026-11-25

### Novedades
- Sincronizar mis dispositivos: mantén tus listas, tareas, notas rápidas y ajustes (tema, reloj, orden) iguales en todos tus dispositivos, incluida la aplicación web, a través de tu propio RustDo Hub. Actívalo en Configuración, en Sincronizar mis dispositivos: tu primer dispositivo obtiene una clave de sincronización y los demás usan la misma dirección del hub y la misma clave. Cada dispositivo conserva sus propios avisos de recordatorio y la posición de sus notas rápidas.
- Las listas que compartes con la familia quedan separadas de tu propia sincronización: los demás solo ven la lista compartida, y tus otros dispositivos se unen a ella solos.
- Para Sincronizar mis dispositivos hace falta RustDo Hub 0.4.0 (actualiza la imagen de Docker o el hub de Windows). También permite que la aplicación web se conecte cuando el hub tiene una dirección https://.
- La guía del hub en Configuración ahora explica cómo sincronizar tus propios dispositivos además de compartir listas.
