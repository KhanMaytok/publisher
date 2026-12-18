// Generated from src/content/novelas and public/portadas for local seeding.

pub struct SeedChapter {
    pub slug: &'static str,
    pub title: &'static str,
    pub position: i64,
    pub body: &'static str,
}

pub struct SeedNovel {
    pub slug: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub position: i64,
    pub cover: &'static str,
    pub chapters: &'static [SeedChapter],
}

pub const NOVELS: &[SeedNovel] = &[
    SeedNovel {
        slug: "cartas-de-sal",
        title: "Cartas de sal",
        summary: "Una cartera regresa a las salinas para entregar la correspondencia rescatada de una oficina inundada.",
        position: 4,
        cover: "/portadas/cartas-de-sal.webp",
        chapters: &[
            SeedChapter {
                slug: "el-saco-blanco",
                title: "El saco blanco",
                position: 1,
                body: r###"El jefe de correos dejó el saco sobre una silla para que se secara. La costura rezumaba agua y en los bordes de los sobres habían aparecido pequeños cristales.

Emilia reconoció entre ellos la letra de su hermana. No la veía desde que vendieron la casa. Sacó aquel sobre primero y lo dejó encima de los demás, boca abajo."###,
            },
            SeedChapter {
                slug: "la-casa-del-algarrobo",
                title: "La casa del algarrobo",
                position: 2,
                body: r###"La primera dirección correspondía a una casa que ya no tenía puerta. En el patio, un hombre limpiaba una mesa con arena para quitarle el salitre.

Leyó el nombre a través del sobre empapado y se apartó para dejar pasar a Emilia. Su mujer había esperado la carta tantos años que ahora necesitaba que alguien se la leyera en voz alta."###,
            },
            SeedChapter {
                slug: "el-remite-borrado",
                title: "El remite borrado",
                position: 3,
                body: r###"Emilia tendió las cartas restantes con pinzas sobre el balcón. A contraluz, algunas palabras volvían a aparecer. En la de su hermana solo pudo leer «jueves» y «mediodía».

Las compuertas se abrían los jueves a esa hora. Se llevó el saco y preparó otro sobre, en blanco, por si tenía que responder antes de encontrar las palabras."###,
            },
            SeedChapter {
                slug: "los-hombres-del-canal",
                title: "Los hombres del canal",
                position: 4,
                body: r###"En el canal trabajaban tres hombres que su hermana había fotografiado de niñas. El más joven recordaba la cámara. También recordaba la última tarde que la había visto por allí.

Emilia le mostró el sobre. El hombre señaló la caseta de la bomba. «Pregúntale a ella», dijo. Dentro, alguien estaba colgando una camisa recién lavada."###,
            },
            SeedChapter {
                slug: "la-caseta",
                title: "La caseta",
                position: 5,
                body: r###"Su hermana salió secándose las manos. Había vuelto hacía seis meses y cuidaba de la bomba desde la última inundación. De día casi no se podía ver la caseta desde la carretera.

Emilia le dio la carta. Las dos miraron el papel hinchado. Su hermana dijo que la había mandado para invitarla a comer y que, si tenía hambre, aún quedaba sopa."###,
            },
            SeedChapter {
                slug: "la-direccion-nueva",
                title: "La dirección nueva",
                position: 6,
                body: r###"Después de comer, salieron con el saco. La hermana de Emilia sabía dónde se habían mudado las familias del extremo del canal. En algunos casos tuvo que acompañarla hasta la cama del destinatario.

Las cartas que no pudieron entregar volvieron con direcciones nuevas a lápiz. Al caer el sol, la hermana escribió la de la caseta en el último sobre, con una letra que ya no tenía que adivinarse."###,
            },
            SeedChapter {
                slug: "los-jueves",
                title: "Los jueves",
                position: 7,
                body: r###"Emilia devolvió el saco vacío. Se quedó con el sobre en blanco y lo usó para anotar lo que llevaría el jueves: pan, naranjas y la fotografía que su hermana había pedido.

A mediodía cruzó las compuertas. Su hermana había puesto dos platos sobre el muro, lejos de la salpicadura. Emilia dejó el pan entre ambos y se sentó a un lado."###,
            },
        ],
    },
    SeedNovel {
        slug: "el-cine-de-las-sombras",
        title: "El cine de las sombras",
        summary: "Una proyeccionista encuentra una película sin créditos en la última sala de su barrio.",
        position: 6,
        cover: "/portadas/el-cine-de-las-sombras.webp",
        chapters: &[
            SeedChapter {
                slug: "ultima-funcion",
                title: "Última función",
                position: 1,
                body: r###"El cine cerraba el domingo. Al desmontar una estantería, Vera encontró una lata de película donde su abuelo guardaba las bombillas de repuesto.

La etiqueta decía «Calle Mayor, invierno». En la primera imagen, una niña comía pipas sobre el mostrador que Vera acababa de vender."###,
            },
            SeedChapter {
                slug: "la-mitad-de-la-calle",
                title: "La mitad de la calle",
                position: 2,
                body: r###"Pasó la bobina a mano. La cámara salía del cine, cruzaba la calle y se detenía delante de una panadería. Allí alguien había cortado la cinta.

Vera llamó al panadero. Le preguntó qué había enfrente de su tienda cuando él era niño. «Una pared para proyectar en verano», le contestó."###,
            },
            SeedChapter {
                slug: "la-grieta",
                title: "La grieta",
                position: 3,
                body: r###"La pared seguía allí, detrás de unos contenedores. Bajo la pintura reciente asomaba una raya blanca, horizontal, a la altura de los ojos.

Vera midió la distancia hasta la cabina y vio que la ventana coincidía con la raya. Su abuelo había proyectado fuera del cine para quien no podía entrar."###,
            },
            SeedChapter {
                slug: "las-sillas",
                title: "Las sillas",
                position: 4,
                body: r###"El sábado sacó seis sillas a la acera. A la hora en que solía empezar la función solo dos estaban ocupadas.

La mujer de la primera fila se llamaba Teresa. Reconoció su delantal de niña en la cinta y prometió traer un carrete que había guardado al cerrar la panadería."###,
            },
            SeedChapter {
                slug: "dos-bobinas",
                title: "Dos bobinas",
                position: 5,
                body: r###"En el segundo carrete aparecía la misma calle vista desde la tienda. La niña de las pipas atravesaba el encuadre y le entregaba algo al hombre de la cabina.

Vera detuvo la cinta. Era la lata donde había encontrado el primer carrete. Teresa le contó que cada vecino filmaba un trozo y se lo devolvía al proyeccionista."###,
            },
            SeedChapter {
                slug: "el-domingo",
                title: "El domingo",
                position: 6,
                body: r###"Colgaron una sábana en la pared. La gente trajo sus propias sillas y, cuando apareció Teresa de niña, ella levantó dos dedos como hacía en la película.

Vera dejó correr el carrete hasta que se acabó. En la pantalla en blanco, el dueño del local de enfrente cruzó la calle y preguntó a cuánto salían las bombillas."###,
            },
            SeedChapter {
                slug: "la-luz-de-fuera",
                title: "La luz de fuera",
                position: 7,
                body: r###"Entregó las llaves del cine el lunes. Antes de bajar la persiana sacó una silla a la calle y la dejó junto a las otras que nadie había recogido.

En el escaparate de la panadería colgaron la lista de las películas de verano. Teresa escribió el primer título con el rotulador de los precios. El domingo siguiente, Vera llegó a tiempo para enfocar."###,
            },
        ],
    },
    SeedNovel {
        slug: "el-invernadero-de-junio",
        title: "El invernadero de junio",
        summary: "Una jardinera descubre que el invernadero municipal conserva semillas de las casas que el río se llevó.",
        position: 2,
        cover: "/portadas/el-invernadero-de-junio.webp",
        chapters: &[
            SeedChapter {
                slug: "el-cristal-roto",
                title: "El cristal roto",
                position: 1,
                body: r###"Clara encontró un sobre debajo del vidrio partido. Llevaba el número de la casa donde había nacido su madre, aunque en aquella calle ya no quedaba una sola pared en pie.

Dentro había tres semillas grises y un papel doblado. «Regar los martes», decía. Era martes. Clara llenó la regadera antes de llamar al ayuntamiento."###,
            },
            SeedChapter {
                slug: "los-numeros-del-rio",
                title: "Los números del río",
                position: 2,
                body: r###"En el almacén recogió otros veintiséis sobres. Al ordenarlos sobre el banco, vio que los números seguían la curva del río. Hasta el salto entre el nueve y el trece coincidía con el antiguo puente.

Clara trazó la curva con tiza. Luego buscó el nombre de su madre en el padrón y descubrió que, el día de la inundación, alguien más dormía en su casa."###,
            },
            SeedChapter {
                slug: "el-visitante",
                title: "El visitante",
                position: 3,
                body: r###"Un hombre dejó los zapatos en la entrada para no pisar el barro. Quería el sobre del número trece. Dijo que su hermano había sembrado aquellas tomateras el último verano.

Clara le pidió que describiera el fruto. El hombre se quedó pensando. «Amarillo, con una mancha verde por debajo». Ella abrió la libreta de siembra por una página que nunca había leído entera."###,
            },
            SeedChapter {
                slug: "la-primera-helada",
                title: "La primera helada",
                position: 4,
                body: r###"La temperatura cayó bajo cero mientras Clara buscaba la llave de la caldera. El visitante regresó con dos mantas y las tendieron sobre los semilleros.

Al amanecer solo una tierra conservaba el calor. Era la del trece. Clara metió un dedo junto al brote y tocó la pared de algo que no era una maceta."###,
            },
            SeedChapter {
                slug: "la-lata",
                title: "La lata",
                position: 5,
                body: r###"Sacaron de la tierra una pequeña caja de hojalata. Dentro había una fotografía de dos mujeres, un recibo de alquiler y la mitad de una sortija.

El visitante señaló a la mujer de la derecha. Clara conocía a la otra por sus manos. Su madre siempre había escondido el pulgar izquierdo en las fotos, desde mucho antes de que Clara supiera por qué."###,
            },
            SeedChapter {
                slug: "la-mesa-larga",
                title: "La mesa larga",
                position: 6,
                body: r###"Clara puso los sobres restantes sobre una mesa y abrió las puertas del invernadero. Cada vecino que reconociera un número podía llevarse semillas con la condición de devolver algunas en otoño.

A última hora quedaba el del trece. El visitante partió en dos la primera plántula que habían trasplantado para separar sus raíces. Esa vez la mano le tembló a ella."###,
            },
            SeedChapter {
                slug: "lo-que-prende",
                title: "Lo que prende",
                position: 7,
                body: r###"En junio, la tomatera del trece dio dos frutos amarillos. Clara cortó uno y dejó el otro madurar hasta que la piel se abrió por un costado.

Lavó las semillas en un colador. Al escribir el número de la casa en el sobre nuevo, añadió debajo los dos apellidos de la fotografía. Dejó sitio para que alguien más pudiera escribir el suyo."###,
            },
        ],
    },
    SeedNovel {
        slug: "el-lago-quieto",
        title: "El lago quieto",
        summary: "Una barquera debe atravesar el lago de su infancia cuando reaparece el embarcadero que daba por perdido.",
        position: 7,
        cover: "/portadas/el-lago-quieto.webp",
        chapters: &[
            SeedChapter {
                slug: "la-boya-roja",
                title: "La boya roja",
                position: 1,
                body: r###"Nuria pasó la mañana remendando una boya roja que el viento había arrojado contra el muro. Desde el muelle se veía la orilla opuesta, pero nadie le pedía ya que cruzara desde que abrieron el túnel.

Al mediodía un muchacho bajó con una maleta. Tenía una postal del antiguo embarcadero y quería saber por qué salía en ella una mujer con su mismo apellido."###,
            },
            SeedChapter {
                slug: "la-postal",
                title: "La postal",
                position: 2,
                body: r###"La mujer era Adela, la abuela de Nuria. Detrás de ella, el agua llegaba al primero de los seis peldaños. Nuria nunca había visto más que el tejado de la caseta asomar durante una sequía.

Dio la vuelta a la postal. La imagen estaba fechada un año después de que subiera el nivel del lago. Al pie se leía «No tires los remos»."###,
            },
            SeedChapter {
                slug: "los-peldanos",
                title: "Los peldaños",
                position: 3,
                body: r###"Bajaron juntos hasta el agua. La rampa de la orilla actual quedaba en seco por primera vez. Entre los juncos había aparecido un escalón y, dos metros más abajo, otro.

Nuria sacó la barca grande, la que todavía conservaba los remos de Adela. El muchacho dejó la maleta en el banco de popa y se quitó la chaqueta."###,
            },
            SeedChapter {
                slug: "debajo-de-la-caseta",
                title: "Debajo de la caseta",
                position: 4,
                body: r###"El desembarco les mojó las botas. Nuria tuvo que empujar la puerta con el hombro. La madera olía a hierba recién cortada, aunque nadie había entrado desde hacía años.

Debajo de la mesa encontraron una soga nueva. Un extremo bajaba por un agujero del suelo. El otro estaba atado a una maleta idéntica a la que el muchacho llevaba."###,
            },
            SeedChapter {
                slug: "la-otra-orilla",
                title: "La otra orilla",
                position: 5,
                body: r###"La maleta contenía facturas y un croquis del antiguo transbordador. El apellido de Adela aparecía al lado de otro, escrito con una tinta más clara: el del muchacho.

En la otra orilla encontraron una placa con ambos nombres y la fecha en que el servicio había terminado. Nadie de su familia le había dicho nunca que Adela remara acompañada."###,
            },
            SeedChapter {
                slug: "los-remos",
                title: "Los remos",
                position: 6,
                body: r###"En el cobertizo había dos bancos con los nombres grabados en la madera. El muchacho pasó el pulgar por el suyo. Había venido para tirar al lago los papeles que le dejó su padre.

Nuria le propuso leerlos primero. Se sentaron dentro de la barca, cada uno con un remo entre las rodillas, y extendieron las hojas encima de la maleta."###,
            },
            SeedChapter {
                slug: "la-vuelta",
                title: "La vuelta",
                position: 7,
                body: r###"Antes de volver, Nuria fijó la boya roja al último peldaño. Al subir el agua, por lo menos alguien sabría dónde quedaba el embarcadero.

El muchacho llevó el ritmo hasta el muelle. Quedaron en cruzar de nuevo el domingo, cuando el túnel estaría abierto y aún habría luz para volver despacio."###,
            },
        ],
    },
    SeedNovel {
        slug: "el-tren-de-las-once",
        title: "El tren de las once",
        summary: "Una revisora encuentra un billete para una estación clausurada y sigue el rastro de la mujer que lo compró.",
        position: 3,
        cover: "/portadas/el-tren-de-las-once.webp",
        chapters: &[
            SeedChapter {
                slug: "billete-de-ida",
                title: "Billete de ida",
                position: 1,
                body: r###"La pasajera dormía con los zapatos puestos sobre la maleta. Cuando Alba le pidió el billete, abrió un ojo y le ofreció un cartón que debía de llevar décadas en algún cajón.

Decía «Peña Seca, 23:04». Alba recordaba aquel nombre de un mapa escolar. Guardó la perforadora y preguntó en qué estación pensaba bajar."###,
            },
            SeedChapter {
                slug: "la-plataforma-baja",
                title: "La plataforma baja",
                position: 2,
                body: r###"Alba llevó el billete a la cabina. El maquinista ubicó Peña Seca sin mirar el mapa. La única plataforma que quedaba estaba a la izquierda, detrás de una hilera de álamos.

«Había que saltar un poco para subir», dijo. Luego redujo la marcha. Alba miró por el cristal y vio dos faroles a la altura del suelo."###,
            },
            SeedChapter {
                slug: "el-equipaje",
                title: "El equipaje",
                position: 3,
                body: r###"La pasajera había desaparecido. Sobre el asiento quedó la maleta, tan liviana que Alba pudo levantarla con un dedo.

En el bolsillo exterior encontró siete sobres y una llave de taquilla. Todos estaban dirigidos a la misma estación. En el más antiguo, debajo del sello, figuraba la letra de su padre."###,
            },
            SeedChapter {
                slug: "el-desvio",
                title: "El desvío",
                position: 4,
                body: r###"A las once y cuatro el tren pasó junto a los álamos. Alba alcanzó a ver a la mujer en el arcén, con los pies muy juntos para no resbalar.

El maquinista frenó pasada la curva. La señal de la vía de servicio seguía encendida. Se miraron sin hablar hasta que Alba abrió la puerta del primer coche."###,
            },
            SeedChapter {
                slug: "la-taquilla",
                title: "La taquilla",
                position: 5,
                body: r###"En Peña Seca, la madera de la taquilla cedió antes de que Alba girara la llave. Dentro no había objetos perdidos. Había recibos, conservados en carpetas por año.

La pasajera esperaba junto al andén. Le mostró el último recibo: el padre de Alba llevaba veinte años pagando por mantener encendido el farol que quedaba a la derecha."###,
            },
            SeedChapter {
                slug: "siete-cartas",
                title: "Siete cartas",
                position: 6,
                body: r###"Abrieron los sobres sobre el banco. En seis, su padre había escrito fechas y horas. En el último, había dibujado el tramo de vía donde la nieve tapaba primero los travesaños.

La mujer dobló el mapa y se lo devolvió. Su hermano había muerto allí el invierno en que dejaron de pasar trenes. Quería llevar una carta a casa, aunque fuera la más corta."###,
            },
            SeedChapter {
                slug: "la-parada",
                title: "La parada",
                position: 7,
                body: r###"Alba acompañó a la mujer al primer coche. Antes de arrancar, volvió a encender el farol derecho y anotó en el libro de ruta la hora y el nombre de la estación.

A la mañana siguiente le preguntaron qué había visto en Peña Seca. Alba escribió «una pasajera» en el parte. Su padre nunca había encontrado una forma tan sencilla de decirlo."###,
            },
        ],
    },
    SeedNovel {
        slug: "la-ciudad-de-las-llaves",
        title: "La ciudad de las llaves",
        summary: "Un cerrajero encuentra una llave que abre un cuarto distinto cada noche y sigue el rastro de su antigua dueña.",
        position: 5,
        cover: "/portadas/la-ciudad-de-las-llaves.webp",
        chapters: &[
            SeedChapter {
                slug: "la-llave-sin-dientes",
                title: "La llave sin dientes",
                position: 1,
                body: r###"Mateo encontró una llave lisa al vaciar la caja de los encargos sin recoger. Tuvo que probarla en la trastienda para convencerse de que no era una pieza decorativa.

La puerta se abrió a una cocina iluminada por una nevera abierta. En la mesa había una taza tibia. Mateo volvió al taller antes de oír quién entraba por el pasillo."###,
            },
            SeedChapter {
                slug: "un-encargo-antiguo",
                title: "Un encargo antiguo",
                position: 2,
                body: r###"Buscó el número de encargo en la libreta. La clienta se llamaba Elisa y no había dejado teléfono. Había pagado la copia con monedas envueltas en un recibo de alquiler.

La dirección quedaba a tres calles. En el portal solo quedaba la huella de un buzón arrancado. Bajo el timbre, alguien había escrito una fecha con lápiz."###,
            },
            SeedChapter {
                slug: "la-habitacion-azul",
                title: "La habitación azul",
                position: 3,
                body: r###"La segunda noche la trastienda dio a una habitación que olía a lana mojada. Sobre la cama había un abrigo azul y una hoja con el plano de un puente.

Mateo reconoció el puente por el ancho de los pilares. Su padre lo cruzaba para ir a trabajar. Le sorprendió ver que, en el plano, alguien había dibujado una puerta bajo el arco central."###,
            },
            SeedChapter {
                slug: "el-puente",
                title: "El puente",
                position: 4,
                body: r###"De día, bajo el arco solo había una placa con el nivel al que había subido el agua cuarenta inviernos antes. Mateo pasó la mano por los remaches.

Detrás del último encontró un sobre. Elisa lo había dejado para quien encontrara la llave. La primera instrucción era sencilla: llevársela al hombre de la bicicleta, antes de que oscureciera."###,
            },
            SeedChapter {
                slug: "el-hombre-de-la-bicicleta",
                title: "El hombre de la bicicleta",
                position: 5,
                body: r###"El hombre llevaba una bicicleta roja con el manillar torcido. La apoyó contra el puente y le pidió a Mateo que abriera el cajetín de las herramientas.

Dentro había otra llave lisa. Había sido de Elisa y el hombre la había usado una vez. Dijo que ella necesitaba dejar abiertas ciertas habitaciones durante una noche más."###,
            },
            SeedChapter {
                slug: "la-puerta-elegida",
                title: "La puerta elegida",
                position: 6,
                body: r###"Mateo esperó en el taller hasta que anocheció. Dejó la primera llave guardada y abrió con la segunda. Al otro lado encontró a Elisa doblando el abrigo azul.

La reconoció por el recibo que asomaba del bolsillo. Ella le pidió que sujetara la puerta mientras entraba el hombre de la bicicleta. Cuando los vio abrazarse comprendió por qué nadie había recogido el encargo."###,
            },
            SeedChapter {
                slug: "el-buzon",
                title: "El buzón",
                position: 7,
                body: r###"Al amanecer la trastienda volvió a ser la trastienda. Mateo guardó los dos encargos juntos y fue al portal. Compró un buzón sencillo y lo fijó donde estaban los agujeros del antiguo.

Al volver al taller encontró un recibo bajo la persiana. Llevaba la fecha de ese día y una sola línea al pie: «Las copias funcionan»."###,
            },
        ],
    },
    SeedNovel {
        slug: "la-ultima-marea",
        title: "La última marea",
        summary: "Tras la muerte de su padre, Inés vuelve al pueblo donde creció. La primera noche, una luz se enciende en el faro clausurado.",
        position: 1,
        cover: "/portadas/la-ultima-marea.webp",
        chapters: &[
            SeedChapter {
                slug: "la-luz-encendida",
                title: "La luz encendida",
                position: 1,
                body: r###"El autobús la dejó en la curva, frente a una marquesina que ya no tenía cristales. Inés reconoció el pueblo por el olor de las redes húmedas, antes de distinguir las primeras casas. Desde allí, el camino bajaba entre muros de piedra hacia el puerto. Hacía diecisiete años que nadie la esperaba al final.

En la panadería habían dejado la llave de la casa dentro de un sobre. Su padre había escrito el nombre de Inés con lápiz, apretando tanto que la última letra casi perforaba el papel.

—Me la dio el martes —dijo la panadera.

Su padre había muerto el lunes. Inés miró el sobre. La panadera volvió a ordenar las barras dentro de la cesta y ninguna de las dos dijo nada más.

La casa olía a jabón y a madera fría. En la cocina había un cuenco con tres limones, uno de ellos blando por debajo. Inés abrió las ventanas y encontró el mar donde lo recordaba, apenas visible entre las chimeneas. La última vez que había dormido allí, su padre todavía subía al faro con una tartera azul que le golpeaba la rodilla a cada paso.

En el cajón de la mesa encontró un cuaderno de tapas negras. Las páginas estaban llenas de horas y direcciones del viento. En las más recientes, su padre había dejado de apuntar la fuerza del mar. Bajo cada fecha había escrito un nombre. Algunos eran de vecinos. Otros figuraban en las lápidas junto a la iglesia.

A las nueve salió al balcón. La luna aún no había subido y las boyas giraban en la entrada del puerto. En la punta del cabo, detrás de la antigua estación de niebla, el faro encendió su linterna.

Giró una vez. Giró dos. En la tercera vuelta, el haz se detuvo sobre el balcón. Inés vio iluminarse el polvo del pasamanos y, al otro extremo de la calle, a la panadera cerrar las cortinas de un tirón.

Desde el interior de la casa llegó un golpe breve, de metal contra madera. Al volver a la cocina, Inés encontró el cuaderno abierto en la mesa. En la última página figuraba su nombre."###,
            },
            SeedChapter {
                slug: "debajo-del-agua",
                title: "Debajo del agua",
                position: 2,
                body: r###"A la mañana siguiente, el mar se retiró lo suficiente para dejar al descubierto los peldaños que unían el puerto con la antigua estación de niebla. Inés recordaba haberlos bajado de niña. A cada paso medía la distancia que la separaba de la superficie por el número de lapas adheridas a las piedras.

Esta vez llevaba el cuaderno dentro del abrigo. Había pasado la noche comparando los nombres con las fechas. El suyo era el único escrito al lado de una hora. Las seis y diecisiete.

En el último escalón encontró a un hombre sentado. Tenía un remo sobre las piernas y unos zapatos demasiado limpios para haber llegado a pie.

—Tu padre venía cuando bajaba la marea —dijo el hombre—. Yo le sujetaba el bote.

Inés le preguntó por la luz. El hombre señaló un ventanuco de la estación, casi a ras del agua. Detrás del cristal había una bombilla apagada y el respaldo de una silla.

—Desde que clausuraron la torre, enciendo esa. La de arriba no sé encenderla.

Le ofreció el remo y apartó la bota de una argolla. El bote, cubierto hasta entonces por la sombra del muelle, asomó con un chasquido. En el banco, junto a un rollo de cuerda, descansaba la tartera azul de su padre.

Inés la abrió. Dentro había una fotografía del puerto, tomada desde el mar. Reconoció la panadería y la casa. En el balcón se distinguían dos personas. Una era su padre, con la mano levantada para hacerse sombra. La otra llevaba el mismo abrigo que ella se había puesto aquella mañana.

Le dio la vuelta a la foto. En el reverso, con la letra apretada de su padre, leyó: «Cuando encienda la luz, espera a que termine de girar».

Al alzar la vista, el hombre ya había soltado la amarra. Eran las seis y dieciséis."###,
            },
            SeedChapter {
                slug: "las-seis-y-diecisiete",
                title: "Las seis y diecisiete",
                position: 3,
                body: r###"Inés saltó al bote y abrió la tartera por segunda vez. Debajo de la foto había un billete de transbordador fechado el día de la muerte de su padre. El hombre del remo le pidió que se sentara en el centro para repartir el peso.

Al dejar atrás el muelle vio encenderse la luz. El haz se posó en una marca blanca sobre el agua. El hombre dejó de remar. Sobre la marca flotaba una segunda embarcación, amarrada a algo que ninguno de los dos alcanzaba a ver."###,
            },
            SeedChapter {
                slug: "la-habitacion-del-farero",
                title: "La habitación del farero",
                position: 4,
                body: r###"Inés subió al faro por una escalera que aún olía a aceite. En el cuarto donde su padre comía, encontró tres platos limpios y un abrigo de su talla. En el bolsillo había otros billetes, todos marcados con fechas futuras.

Se sentó a ordenar los billetes. El último terminaba en blanco justo donde debía ir el nombre del pasajero. El de aquella mañana ya tenía escrito el suyo."###,
            },
            SeedChapter {
                slug: "las-voces-del-muelle",
                title: "Las voces del muelle",
                position: 5,
                body: r###"La panadera la esperaba al bajar. Le contó que, cuando la luz se detenía, algunos vecinos podían alcanzar a quien todavía no había hecho el último cruce. Su padre había estado llevando los nombres para que nadie quedara esperando en el puerto.

Inés abrió el cuaderno. Entre las últimas páginas encontró una línea que no recordaba haber visto. Bajo su nombre, en letra más pequeña, estaba el de su padre."###,
            },
            SeedChapter {
                slug: "el-ultimo-cruce",
                title: "El último cruce",
                position: 6,
                body: r###"La siguiente noche, Inés volvió a la estación de niebla y esperó a que el haz terminara de girar. Volvió a verse aquella otra barca. Su padre estaba sentado de espaldas, con los brazos dentro de las mangas para no enfriarse.

Inés le acercó la tartera. Él la abrió y sacó la foto que ella había dejado dentro. La miró un rato antes de preguntarle si todavía quedaban limones en la cocina."###,
            },
            SeedChapter {
                slug: "marea-de-regreso",
                title: "Marea de regreso",
                position: 7,
                body: r###"Al amanecer, la panadera encontró a Inés desenredando la soga del bote. Le ofreció pan caliente y preguntó si iba a quedarse. Inés señaló el faro. Le faltaba una bombilla al ventanuco de la estación.

Compró una antes de subir a casa. En el cuaderno anotó la hora de la próxima marea, cerró la ventana de la cocina y dejó dos limones en el cuenco."###,
            },
        ],
    },
];
