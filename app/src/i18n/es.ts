import { knownFormationName } from "../formationNames";
// The Spanish text of the UI: the same shape as `en.ts` (a missing or extra key fails the build), in the football
// Spanish of Spain, whose conventions the dates and numbers follow too (see `index.ts`). It speaks to the player as
// "tú", as games in Spanish do. The comments in `en.ts` say what each string is for.
//
// Spanish puts the plural after every number but 1 ("0 cambios", "1 cambio"), and the words after a count agree with
// its noun ("1 cambio aplicado", "3 cambios aplicados"), so the sentences with a count are written out for one and for
// many.

import type { MassEntity } from "../types";
import { PERCENT_CLAUSES, RELEASE_CLAUSES } from "../clauseKinds";
import type { ErrorTexts, Strings } from "./en";
import { fieldName } from "./fieldNames";

const numbers = new Intl.NumberFormat("es-ES");
const percents = new Intl.NumberFormat("es-ES", { maximumFractionDigits: 1 });

/**
 * A count or an amount with the thousands separators of the language: "12.345", but "1234", as Spanish leaves four
 * digits whole.
 */
const format = (value: number) => numbers.format(value);

/** "0 cambios", "1 cambio", "12.345 cambios". */
const changes = (count: number) => (count === 1 ? "1 cambio" : `${format(count)} cambios`);

/** For the places that say how many changes there are, which may be none: "Ningún cambio", "3 cambios". */
const changeCount = (count: number) => (count === 0 ? "Ningún cambio" : changes(count));

/** "1 valor sin tocar", "12 valores sin tocar". */
const toFreeze = (frozen: boolean, count: number) => `${format(count)} por ${frozen ? "congelar" : "descongelar"}`;

const valuesLeftAlone = (count: number) =>
  count === 1 ? "1 valor sin tocar" : `${format(count)} valores sin tocar`;

/** What each list holds, for one and for many. Every one of them is masculine, so the words around them are too. */
const nouns: Record<MassEntity, { one: string; many: string }> = {
  player: { one: "jugador", many: "jugadores" },
  staff: { one: "empleado", many: "empleados" },
  club: { one: "club", many: "clubes" },
};

/** "237 jugadores", "1 empleado", "12 clubes". */
const entityCount = (entity: MassEntity, count: number) =>
  `${format(count)} ${count === 1 ? nouns[entity].one : nouns[entity].many}`;

const SQUAD_STATUSES: Partial<Record<number, string>> = {
  1: "Jugador estrella",
  2: "Jugador importante",
  3: "Titular habitual",
  4: "Jugador de plantilla",
  5: "Revulsivo",
  7: "Jugador secundario",
  9: "Suplente de emergencia",
  10: "Promesa emergente",
  11: "Promesa de futuro",
  13: "Joven",
  15: "Portero titular",
  16: "Portero de copa",
  17: "Portero de copa nacional",
  20: "Suplente",
  21: "Suplente de emergencia",
  22: "Prescindible",
};

/** The name of the field a failure names. */
const field = (key: string | undefined) => fieldName(es, key ?? "");

/** The noun of the kind of record a failure names, or "registro" when it names none. */
const recordNoun = (entity: string | undefined) =>
  entity === "player" || entity === "staff" || entity === "club" ? nouns[entity].one : "registro";

/** The reasons the Rust side gives for a field that cannot be changed some way. */
const UNSUPPORTED: Partial<Record<string, string>> = {
  "a date can only be set": "una fecha solo se puede fijar",
  "it is changed one person at a time": "se cambia persona a persona",
  "the game does not give this award in this save": "el juego no entrega este premio en esta partida",
  "the youngest age is above the oldest": "la edad mínima supera la máxima",
  "the new value is not one of the game's own records of that kind":
    "el nuevo valor no es uno de los registros del propio juego de ese tipo",
  "it holds a value the editor cannot name": "tiene un valor que el editor no sabe nombrar",
  "the game's records of the player's positions do not read as expected":
    "los registros que el juego guarda de las posiciones del jugador no se leen como se esperaba",
  "the player's position records changed after this edit; undo newer position edits first":
    "los registros de posiciones del jugador cambiaron después de esta edición; deshaz antes las ediciones de posición más recientes",
};

const reload = "vuelve a leer los datos e inténtalo de nuevo";

/** The lists of a club's staff, as `staff.noRoom` names them. */
const STAFF_DEPARTMENTS: Partial<Record<string, string>> = {
  medical: "del personal médico",
  coaching: "del cuerpo técnico",
  scouting: "de ojeadores",
};

/** The kinds of contract clauses and bonuses, by the codes contracts hold them as (see `en.ts`). */
const CLAUSE_NAMES_ES: Partial<Record<number, string>> = {
  0: "Cláusula de rescisión por traspaso mínimo",
  1: "Cláusula de rescisión por descenso",
  2: "Cláusula de rescisión si no asciende",
  3: "Aumento salarial anual",
  4: "Aumento salarial por ascenso",
  5: "Rebaja salarial por descenso",
  6: "Cláusula de rescisión por oferta de puesto técnico",
  7: "Rescisión en cualquier momento",
  8: "Porcentaje de futura venta",
  9: "Porcentaje de futura venta sobre el beneficio",
  10: "Prima por objetivo de goles en la temporada",
  11: "Ampliación de un año tras partidos de liga",
  12: "Igualar al que más cobra",
  13: "Salario tras alcanzar partidos de liga del club",
  14: "Aumento salarial por ascenso a primera división",
  15: "Rebaja salarial por descenso de primera división",
  16: "Cláusula de rescisión por traspaso mínimo (clubes extranjeros)",
  17: "Cláusula de rescisión por traspaso mínimo (clubes de una división superior)",
  18: "Cláusula de rescisión por traspaso mínimo (clubes nacionales)",
  19: "Salario tras alcanzar partidos internacionales",
  20: "Salario pagado por un patrocinador",
  21: "Parte de la taquilla",
  22: "Ampliación opcional del contrato por parte del club",
  23: "Sin indemnización si le ofrecen ser entrenador",
  24: "Indemnización necesaria para salir",
  25: "Ampliación de un año si asciende",
  26: "Ampliación de un año si evita el descenso",
  27: "Cláusula de rescisión por traspaso mínimo (clubes en la Copa de Campeones)",
  28: "Contrato garantizado",
  29: "Ampliación automática si asciende",
  30: "Cláusula de rescisión por lesión",
  31: "Cláusula de rescisión por traspaso mínimo (clubes en competiciones continentales)",
  32: "Prima por partido jugado",
  33: "Prima por gol",
  34: "Prima por portería a cero",
  37: "Prima por partido internacional",
  38: "Prima por suplente no utilizado",
  39: "Prima por asistencia",
  40: "Prima por objetivo de asistencias en la temporada",
  41: "Prima combinada por objetivo de goles y asistencias en la temporada",
  55: "Cláusula de rescisión activa por descenso",
  56: "Cláusula de rescisión activa si no asciende",
  57: "Cláusula de rescisión por traspaso mínimo (fijada por comité)",
};

/** A member of staff's tendencies by the game's id for them (see `en.ts`). */
const TENDENCY_NAMES_ES: Partial<Record<number, string>> = {
  1: "Fichar jugadores del país",
  2: "Gastar en fichajes de cantera",
  3: "Fichar muchos juveniles",
  4: "Fichar sub-24 para el primer equipo",
  5: "Gastar el presupuesto en un jugador",
  6: "Tener una plantilla amplia",
  15: "Usar jóvenes en copas de poca prioridad",
  16: "Convocar un portero suplente",
  17: "Hacer cambios tácticos pronto",
  19: "Adaptar los jugadores a su táctica",
  20: "Usar delantero referencia",
  21: "Usar el contraataque",
  22: "Convocar jugadores del país para la selección",
  24: "Fichar jugadores de divisiones inferiores",
  25: "Usar el mercado de cesiones",
  27: "Contratar un entrenador con experiencia",
  31: "Contratar un entrenador extranjero",
  33: "Contratar un entrenador de la casa",
  34: "Contratar un entrenador joven",
  35: "Contratar a un exjugador como entrenador",
  36: "Contratar un entrenador del país",
  37: "Contratar a un compatriota como entrenador",
  38: "Apoyarse en el balón parado",
  39: "Contratar director deportivo para fichajes y contratos del primer equipo",
  40: "Contratar director deportivo para fichajes y contratos de la cantera",
  48: "Gesto: anima a la grada",
  49: "Gesto: discute con los árbitros",
  50: "Gesto: se sienta tranquilo",
  51: "Gesto: recorre el área técnica",
  52: "Gesto: se sienta en la grada",
  53: "Vestimenta: traje",
  54: "Vestimenta: chándal",
  55: "Vestimenta: informal",
  57: "Trabajar sin segundo entrenador",
  58: "Pagar los traspasos al contado",
  59: "Buscar fichajes de renombre",
  60: "Ofrecer grandes subidas de sueldo por ascenso",
  61: "Ofrecer grandes bajadas de sueldo por descenso",
  62: "Dispuesto a trabajar en divisiones inferiores",
  63: "Usar al portero suplente en copas nacionales",
  65: "Usar al portero suplente en copas continentales",
  69: "No usa analistas",
  72: "Priorizar las copas nacionales sobre la liga",
  73: "Priorizar las copas continentales sobre la liga",
  75: "Dar libertad creativa",
  76: "Usar marcaje al hombre",
  77: "Mantiene la defensa adelantada",
  78: "Replegarse para proteger la ventaja",
  79: "Usar los cambios",
  80: "Usa centros",
  81: "Busca desdoblar por dentro",
  82: "Busca desdoblar por fuera",
  84: "Lleva el balón hasta el área",
  85: "Sale jugando desde atrás",
  87: "Obligar al rival a jugar por dentro",
  89: "Juega por las bandas",
  90: "Usa presión intensa",
  91: "Usa presión tras pérdida",
  92: "Fichar jóvenes para venderlos con beneficio",
  93: "Fichar sub-22 para el primer equipo",
  94: "Influido por la afición",
  95: "Intenta evitar los centros",
  96: "Delega en un entrenador de balón parado",
  97: "Usar extremos a pierna cambiada",
  98: "Usar cláusulas de recompra",
  99: "Fichar jugadores polivalentes",
  100: "Tener líderes con experiencia en la plantilla",
};

/** Promises by FM's number for them (see `en.ts`). */
const PROMISE_NAMES_ES: Partial<Record<number, string>> = {
  1: "Tiempo de juego",
  208: "Demarcación y rol preferidos",
};

/** Reasons to be unhappy, by the codes the game keeps them as (see `en.ts`). */
const CONCERN_MOTIVES_ES: Partial<Record<number, string>> = {
  570: "Preocupado por el mal ambiente del vestuario",
  596: "Excluido de la lista de una competición",
  652: "Quiere ser titular en más partidos",
  808: "Cree que un compañero ha recibido un trato injusto",
  811: "Cree que un compañero tiene razón en que hay que arreglar el mal ambiente del vestuario",
  926: "No cree que un compañero merezca los minutos que quiere",
};

/** Players' traits (preferred moves), by their bit in the game's mask (see `en.ts`). */
const TRAIT_NAMES_ES: readonly string[] = [
  "Conduce el balón por la izquierda",
  "Conduce el balón por la derecha",
  "Conduce el balón por el centro",
  "Se mete en el área rival",
  "Se desmarca a los espacios",
  "Sube al ataque siempre que puede",
  "Juega pases cortos y sencillos",
  "Intenta pases definitivos a menudo",
  "Dispara desde lejos",
  "Dispara con potencia",
  "Coloca los disparos",
  "Golpea con efecto",
  "Le gusta regatear al portero",
  "Le gusta romper el fuera de juego",
  "Usa el exterior del pie",
  "Marca de cerca al rival",
  "Provoca a los rivales",
  "Protesta a los árbitros",
  "Juega de espaldas a la portería",
  "Baja a recibir el balón",
  "Hace paredes",
  "Le gusta hacer vaselinas al portero",
  "Marca el ritmo del juego",
  "Intenta chilenas",
  "Busca el pase antes que el disparo",
  "No juega balones al hueco",
  "Detiene el juego",
  "Se pasa el balón por delante del rival",
  "Se pasa el balón a la derecha antes de regatear",
  "Se pasa el balón a la izquierda antes de regatear",
  "Se recrea con el balón",
  "Llega tarde al área rival",
  "Intenta salir jugando de los apuros",
  "Se queda siempre atrás",
  "Evita usar la pierna mala",
  "Intenta jugadas de fantasía",
  "Intenta faltas lejanas",
  "Se lanza al suelo en las entradas",
  "No se lanza al suelo en las entradas",
  "Recorta hacia dentro",
  "Se pega a la banda",
  "Anima al público",
  "Intenta disparos al primer toque",
  "Intenta pases largos",
  "Le gusta recibir al pie",
  "Lanza las faltas con potencia",
  "Le gusta regatear una y otra vez",
  "Le gusta cambiar el juego a la otra banda",
  "Se retirará en lo más alto",
  "Jugará al fútbol tanto tiempo como pueda",
  "Tiene un saque de banda largo y tenso",
  "Conduce el balón a menudo",
  "Conduce el balón pocas veces",
  "Intenta mejorar la pierna mala",
  "Delantero de referencia estático",
  "Usa el saque de banda largo para iniciar contraataques",
  "Evita los disparos lejanos",
  "Recorta hacia dentro desde la banda izquierda",
  "Recorta hacia dentro desde la banda derecha",
  "Centra pronto",
  "Saca el balón jugado desde la defensa",
  // Bits 61 and 62 are no trait in FM27: the game shows nothing for them.
  "",
  "",
  "Juega el balón con los pies",
];

/** What a check is about, from the key a failure gives, with a capital. */
const checkName = (key: string | undefined) => {
  const name = (es.checks as Partial<Record<string, string>>)[key ?? ""] ?? key ?? "";
  return name.charAt(0).toUpperCase() + name.slice(1);
};

/** The name of a job code a failure gives, as `jobs` below has it. */
const jobName = (code: string | undefined) => (es.jobs as Partial<Record<number, string>>)[Number(code)] ?? code;

const errors: ErrorTexts = {
  "guard.unknownBuild": () =>
    "FM Lens no se ha probado con esta versión del juego. La edición seguirá desactivada hasta que se valide.",
  "guard.careerChanged": () => "FM ha movido sus datos desde que FM Lens los leyó. Pulsa Recargar datos y vuelve a intentarlo.",
  "guard.failed": (p) =>
    `${checkName(p.check)}: no han superado las comprobaciones en esta versión del juego, así que FM Lens no ` +
    "los cambia.",
  "edit.unknownField": (p) => `Aquí no hay ningún campo editable llamado «${p.field}».`,
  "edit.outOfRange": (p) => `${p.value} no es un valor válido para ${field(p.field)}: admite de ${p.min} a ${p.max}.`,
  "edit.notADate": (p) => `${p.value} no es una fecha válida para ${field(p.field)}.`,
  "edit.notAChoice": (p) => `${p.value} no es uno de los valores que admite ${field(p.field)}.`,
  "edit.taken": (p) => `El dorsal ${p.value} está ocupado: lo lleva ${p.name ?? "otro jugador"}.`,
  "edit.unsupported": (p) => `${field(p.field)} no se puede cambiar así: ${UNSUPPORTED[p.reason] ?? p.reason}.`,
  "edit.moved": (p) => `Este ${recordNoun(p.entity)} ha cambiado de sitio en la memoria del juego; ${reload}.`,
  "edit.noRecord": (p) => `${field(p.field)} no se puede cambiar aquí: su registro falta o no supera la comprobación.`,
  "edit.unset": (p) => `${field(p.field)} no está fijado en el juego, así que no se ha tocado.`,
  "edit.implausible": (p) =>
    `${field(p.field)} marca ${p.value}, un valor que no puede tener; por seguridad, no se ha tocado.`,
  "edit.notApplied": (p) => `${field(p.field)}: se escribió ${p.wrote}, pero al releerlo dio ${p.read}.`,
  "edit.conflict": (p) =>
    `${field(p.field)} vale ahora ${p.found}, no ${p.expected}: el juego lo ha cambiado desde entonces.`,
  "move.moved": () => `El jugador ha cambiado de sitio en la memoria del juego; ${reload}.`,
  "move.notAClub": () => "Este club no tiene un primer equipo al que pueda unirse el jugador.",
  "move.freeAgent": () => "El jugador no tiene club; los agentes libres aún no se pueden traspasar.",
  "move.sameClub": () => "El jugador ya está en este club.",
  "move.noNationalTeam": () => "Este país no tiene esa selección.",
  "move.managesAlready": () => "Ya diriges esta selección.",
  "move.transferPending": () => "El jugador ya tiene un traspaso acordado para más adelante.",
  "move.noOffers": () => "Ningún club tiene una oferta por el jugador.",
  "move.onLoan": () => "El jugador está cedido; los jugadores cedidos aún no se pueden traspasar.",
  "move.playerCoach": () => "Los jugadores-entrenadores no se pueden traspasar: también trabajan como personal.",
  "move.unusualContract": () => "El contrato del jugador no es un contrato de jugador corriente.",
  "move.you": () => "Ese eres tú. Cambia de club desde FM.",
  "move.menAndWomen": () => "Uno de los clubes es masculino y el otro, femenino.",
  "move.notListed": () => "Las listas de la plantilla no tienen al jugador donde deberían.",
  "move.noRoom": (p) =>
    `La lista de la plantilla del club no tiene sitio para otro jugador (ahora ${p.players}) y el editor no puede ` +
    "ampliarla.",
  "move.outOfRange": (p) => `${p.value} no es un valor válido para ${field(p.field)}: admite de ${p.min} a ${p.max}.`,
  "move.changed": () => `El juego ha cambiado esa memoria desde entonces; ${reload}.`,
  "move.notApplied": () => "Se escribió en la memoria, pero al releerla dio otra cosa.",
  "heal.notInjured": () => "El jugador no tiene ninguna lesión que curar.",
  "ban.notBanned": () => "El jugador no tiene ninguna sanción que levantar.",
  "call.unavailable": () => "FM no puede hacer este cambio en esta versión.",
  "call.declined": () => "FM no hizo el cambio.",
  "objective.changed": () => "Los objetivos de FM han cambiado. Abre el club de nuevo.",
  "objective.notAllowed": () => "FM no admite ese objetivo aquí.",
  "loan.futureFee": () =>
    "Esta cesión tiene un traspaso futuro. Terminarla antes haría que FM completara el traspaso.",
  "loan.joinedOther": (p) => `FM terminó la cesión, pero fichó por ${p.club} en lugar de volver.`,
  "injury.already": () => "Ya está lesionado. Cúralo primero.",
  "injury.noKind": () => "FM no tiene esa lesión.",
  "cohesion.none": () => "FM aún no le ha dado familiaridad con este club.",
  "cohesion.changed": (p) =>
    `Su familiaridad con el club vale ahora ${p.found}: el juego la ha cambiado desde entonces, así que no se ha tocado.`,
  "tactics.changed": () => "El juego ha cambiado desde entonces su familiaridad con la táctica, así que no se ha tocado.",
  "list.missing": () => `Esa entrada ya no está en la lista; ${reload}.`,
  "relation.missing": () => `Esa nacionalidad o formación ya no está en la lista del jugador; ${reload}.`,
  "relation.noRoom": () =>
    "La lista del jugador no tiene sitio y el editor no puede ampliarla; cambia una de sus entradas en su lugar.",
  "relation.target": () => "No es un país ni un club del juego del tipo que admite esta entrada.",
  "relation.same": () => "El jugador ya tiene eso.",
  "preference.target": () => "Elige un club en lugar de un club, y otra persona en lugar de una persona.",
  "preference.same": () => "Eso ya está en la lista.",
  "preference.full": () => "La lista está llena.",
  "language.same": () => "Eso ya está en la lista.",
  "ground.none": () => "No se ha podido leer el estadio del club.",
  "ground.same": () => "El club ya juega en este estadio.",
  "club.sameName": () => "El club ya tiene ese nombre.",
  "club.badName": () => "Un nombre tiene de 1 a 50 caracteres, sin comillas.",
  "club.nameFileBlocked": () =>
    "Permite FM Lens en Gestión de apps y vuelve a intentarlo.",
  "club.nameFile": () => "FM Lens no pudo guardar el nombre en la carpeta de FM, así que no se cambió nada.",
  "language.own": () => "FM no lista el idioma propio de una persona.",
  "language.full": () => "La lista está llena.",
  "relation.rule": (p) => `La regla de formación local ${p.rule} no es de las que escribe el editor.`,
  "staff.you": () => "Eres tú, el mánager que controlas.",
  "staff.unemployed": () => "Este miembro del personal no tiene club.",
  "board.unavailable": () => "Todavía no se pueden intercambiar puestos de la directiva en esta versión del juego.",
  "board.notSeat": () => "Solo un propietario, presidente o directivo puede intercambiar su puesto.",
  "board.unusual": () => "Esta directiva está organizada de una forma que FM Lens no puede intercambiar con seguridad.",
  "staff.role": () =>
    "El club o uno de sus equipos apunta directamente a este miembro del personal (como un equipo a su mánager); " +
    "de moverlo se encarga el propio juego.",
  "staff.notListed": () => "Las listas de personal del club no lo tienen donde deberían.",
  "staff.noRoom": (p) =>
    `La lista ${STAFF_DEPARTMENTS[p.department] ?? `de ${p.department}`} del club no tiene sitio para nadie más ` +
    `(ahora ${p.staff}) y el editor no puede ampliarla.`,
  "staff.job": (p) => `El editor todavía no mueve al personal con el puesto de ${jobName(p.job)} ni da ese puesto.`,
  "staff.directorTaken": () => "El club ya tiene un director deportivo.",
  "squad.noTeam": () => `El club no tiene ese equipo o no supera la comprobación; ${reload}.`,
  "captain.notInTeam": () =>
    "El jugador no juega en este equipo; el capitán solo puede ser uno de los jugadores del propio equipo.",
  "captain.unchanged": () => "El jugador ya tiene ese papel.",
  "session.notRunning": () =>
    "Football Manager 27 no se está ejecutando. Inicia el juego, carga una partida y vuelve a intentarlo.",
  "session.noSuchProcess": () => "FM27 se ha cerrado o reiniciado. Carga una partida y vuelve a conectar.",
  "session.noCareer": () => "No hay ninguna partida cargada en FM27. Carga una partida y conecta.",
  "attributes.level": () => "Elige un valor del 1 al 20.",
  "session.playersNotFound": () => "No hay ninguna partida cargada en FM27. Carga una partida y conecta.",
  "session.severalRunning": (p) => `Hay ${p.count} copias de ${p.exe ?? "fm.exe"} en ejecución (${p.pids}); elige una.`,
  "session.notGenuine": () =>
    "FM Lens no ha podido verificar esta copia de FM. Verifica los archivos del juego en Steam y vuelve a conectar.",
  "session.pluginNotLoaded": () =>
    "Los datos del juego aún no se han cargado; espera al menú principal y vuelve a intentarlo.",
  "session.unsupportedEdition": (p) => `FM${p.edition} aún no es compatible.`,
  "session.unknownEdition": () => "No se ha podido saber qué Football Manager es este.",
  "memory.win32": (p) => `Windows ha rechazado una operación (${p.operation}, error ${p.code}).`,
  "memory.read": (p) => `No se ha podido leer la memoria del juego (error del sistema ${p.code}).`,
  "memory.write": (p) => `No se ha podido escribir en la memoria del juego (error del sistema ${p.code}).`,
  "memory.readOnly": () => "El juego se abrió solo para lectura; Windows no ha permitido escribir.",
  "memory.notWritable": () =>
    "Esa dirección no está en la memoria de datos modificable del juego, así que no se ha escrito.",
  "memory.invalidPe": () => "No se ha podido leer el módulo del juego.",
  "memory.invalidMachO": () => "No se ha podido leer el módulo del juego.",
  "memory.mach": (p) => `macOS ha rechazado una operación (${p.operation}, error ${p.code}).`,
  "memory.posix": (p) => `macOS ha rechazado una operación (${p.operation}, errno ${p.code}).`,
  "memory.noBridge": () =>
    "FM27 se inició sin el ayudante de FM Lens. Cuando termines la configuración, cierra FM27 y vuelve a " +
    "iniciarlo desde Steam.",
  "memory.bridge": (p) => `El puente de FM Lens en el juego no ha entregado la memoria (${p.reason}).`,
  "setup.steamRunning": () =>
    "El ayudante está instalado, pero Steam está abierto y no se ha configurado la opción de lanzamiento. Cierra " +
    "Steam y vuelve a pulsar Configurar, o introduce tú la opción de lanzamiento.",
  "setup.noSteamAccount": () =>
    "No se ha encontrado ninguna cuenta de Steam en este Mac; abre Steam e inicia sesión una vez.",
  "setup.noLibrary": (p) => `Falta un archivo del puente en la aplicación: ${p.path}`,
  "setup.unknownConfig": (p) => `${p.path} no tiene un formato que FM Lens conozca, así que no se ha tocado.`,
  "setup.io": (p) => `${p.path}: ${p.error}`,
  "app.internal": () => "Se ha producido un error inesperado en la aplicación.",
  "app.notConnected": () => "No hay conexión con el juego.",
  "app.notFound": (p) =>
    `No hay ningún ${recordNoun(p.entity)} con el ID ${p.uid} en las listas; vuelve a leer los datos.`,
  "app.dataChanged": () => `Estos datos han cambiado en el juego; ${reload}.`,
  "app.noChange": (p) => `No existe el cambio ${p.id}.`,
  "app.alreadyUndone": () => "Este cambio ya se ha deshecho.",
  "app.permanent": () => "Este cambio no se puede deshacer.",
  "app.earlierGame": () =>
    "Este cambio se hizo antes de que FM se cerrara o cargara una partida, así que ya no se puede deshacer.",
  "export.failed": (p) => `No se ha podido escribir el archivo: ${p.reason}`,
  "export.notAllowed": (p) =>
    `FM Lens no puede escribir en ${p.folder}. Si macOS ha preguntado si puede usar tu carpeta Documentos, ` +
    "permítelo en Ajustes del Sistema › Privacidad y seguridad › Archivos y carpetas y vuelve a exportar.",
  "export.blocked": (p) =>
    `FM Lens no puede guardar en ${p.folder}. Si Seguridad de Windows lo bloquea, permite FM Lens en Protección ` +
    "contra ransomware › Permitir una aplicación a través del acceso controlado a carpetas y vuelve a exportar.",
  "export.noFolder": () => "No hay ninguna carpeta a la que exportar.",
  "export.notExported": () => "Ese no es un archivo que haya exportado FM Lens.",
  "editLog.empty": () => "Todavía no se ha registrado ningún cambio.",
  "export.openFailed": (p) => `No se ha podido abrir: ${p.reason}`,
  "mass.noOperations": () => "Elige al menos un campo que cambiar.",
  "mass.tooMany": (p) =>
    `Hay ${p.count} resultados. Para una edición masiva, acota la búsqueda o los filtros a ${p.limit} como máximo.`,
  "mass.outOfDate": () => "Esta vista previa está desfasada. Vuelve a generar la vista previa de la edición masiva.",
  "mass.selectionChanged": () =>
    "No se ha encontrado parte de lo que has seleccionado. Borra la selección y vuelve a elegir.",
};

export const es: Strings = {
  attributes: {
    // Técnicos
    corners: "Saques de esquina",
    crossing: "Centros",
    dribbling: "Regate",
    finishing: "Remate",
    first_touch: "Control",
    free_kicks: "Lanzamiento de faltas",
    heading: "Cabeceo",
    long_shots: "Tiros lejanos",
    long_throws: "Saque de banda largo",
    marking: "Marcaje",
    passing: "Pases",
    penalty_taking: "Penaltis",
    tackling: "Entradas",
    technique: "Técnica",
    // Mentales
    aggression: "Agresividad",
    anticipation: "Anticipación",
    bravery: "Valentía",
    composure: "Serenidad",
    concentration: "Concentración",
    decisions: "Decisiones",
    determination: "Determinación",
    flair: "Talento",
    leadership: "Liderazgo",
    off_the_ball: "Desmarques",
    positioning: "Colocación",
    teamwork: "Juego en equipo",
    vision: "Visión",
    work_rate: "Sacrificio",
    // Físicos
    acceleration: "Aceleración",
    agility: "Agilidad",
    balance: "Equilibrio",
    jumping_reach: "Alcance de salto",
    natural_fitness: "Recuperación física",
    pace: "Velocidad",
    stamina: "Resistencia",
    strength: "Fuerza",
    // Portero (el control y los pases son los de Técnicos)
    aerial_reach: "Alcance aéreo",
    command_of_area: "Mando en el área",
    communication: "Comunicación",
    eccentricity: "Excentricidad",
    handling: "Blocaje",
    kicking: "Saque con el pie",
    one_on_ones: "Uno contra uno",
    punching: "Despeje de puños (tendencia)",
    reflexes: "Reflejos",
    rushing_out: "Salidas (tendencia)",
    throwing: "Saque con la mano",
    // Ocultos
    consistency: "Regularidad",
    dirtiness: "Juego sucio",
    important_matches: "Partidos importantes",
    injury_proneness: "Propensión a lesiones",
    versatility: "Versatilidad",
    // Pies
    left_foot: "Pie izquierdo",
    right_foot: "Pie derecho",
  },

  attributeNotes: {
    // Técnicos
    corners: "Calidad de los saques de esquina.",
    crossing: "Precisión de los centros desde la banda.",
    dribbling: "Control del balón en carrera.",
    finishing: "Acierto al definir las ocasiones.",
    first_touch: "Limpieza al controlar el balón cuando llega.",
    free_kicks: "Calidad de las faltas directas, a puerta o al área.",
    heading: "Precisión de los remates y pases de cabeza.",
    long_shots: "Peligro de los tiros desde fuera del área.",
    long_throws: "Distancia y fuerza de los saques de banda.",
    marking: "Capacidad para seguir de cerca a un rival y anularlo.",
    passing: "Precisión de los pases, cortos y largos.",
    penalty_taking: "Fiabilidad al lanzar penaltis.",
    tackling: "Capacidad para quitar el balón sin hacer falta.",
    technique: "Calidad con el balón: permite los pases, tiros y controles más difíciles.",
    // Mentales
    aggression: "Disposición a entrar al choque.",
    anticipation: "Capacidad para leer la jugada antes de que ocurra.",
    bravery: "Disposición a arriesgar el físico para ganar el balón.",
    composure: "Calma bajo presión, con el balón o ante la portería.",
    concentration: "Cuánto dura la atención, sobre todo al final de los partidos.",
    decisions: "Frecuencia con la que se elige la mejor opción.",
    determination: "Empeño por seguir y ganar, incluso con el marcador en contra.",
    flair: "Tendencia a intentar lo inesperado.",
    leadership: "Capacidad para animar y organizar a los compañeros. Cuenta sobre todo en un capitán.",
    off_the_ball: "Capacidad para encontrar espacios cuando el equipo tiene el balón.",
    positioning: "Capacidad para cubrir espacios cuando el rival tiene el balón.",
    teamwork: "Seguimiento de las instrucciones del equipo y trabajo para los demás.",
    vision: "Cantidad de opciones de pase que se ven, también las difíciles.",
    work_rate: "Cuánto se corre durante todo el partido.",
    // Físicos
    acceleration: "Rapidez para alcanzar la velocidad máxima.",
    agility: "Rapidez para girar, arrancar y frenar.",
    balance: "Capacidad para mantenerse en pie, con el balón y en los choques.",
    jumping_reach: "Altura máxima que se alcanza al saltar. La estatura también cuenta.",
    natural_fitness: "Cómo se mantiene la forma entre partidos y con la edad.",
    pace: "Velocidad máxima.",
    stamina: "Cuánto se aguanta un ritmo alto antes de cansarse.",
    strength: "Capacidad para aguantar a los rivales y ganarles los choques.",
    // Portero
    aerial_reach: "Altura a la que llega el portero para atrapar o despejar el balón.",
    command_of_area: "Dominio del portero sobre el área y los balones que llegan a ella.",
    communication: "Capacidad del portero para organizar a la defensa.",
    eccentricity: "Tendencia del portero a hacer lo inesperado, como regatear o subir a rematar un córner.",
    handling: "Seguridad al atrapar el balón sin soltarlo.",
    kicking: "Distancia y precisión de los saques con el pie.",
    one_on_ones: "Rendimiento del portero ante un atacante en solitario.",
    punching: "Frecuencia con la que el portero despeja de puños en vez de atrapar.",
    reflexes: "Rapidez del portero para reaccionar a los tiros.",
    rushing_out: "Frecuencia con la que el portero sale a por balones al hueco y atacantes.",
    throwing: "Distancia y precisión de los saques con la mano.",
    // Ocultos
    consistency: "Frecuencia con la que se alcanza el nivel habitual.",
    dirtiness: "Frecuencia con la que se hacen faltas y se juega al límite del reglamento.",
    important_matches: "Rendimiento en los partidos grandes.",
    injury_proneness: "Facilidad para lesionarse.",
    versatility: "Rapidez para adaptarse a nuevas posiciones y funciones.",
    // Pies
    left_foot: "Calidad con el pie izquierdo.",
    right_foot: "Calidad con el pie derecho.",
  },

  staffAttributes: {
    // Entrenamiento
    attacking: "Ataque",
    defending: "Defensa",
    fitness: "Preparación física",
    goalkeeping: "Porteros",
    possession: "Posesión",
    set_pieces: "Balón parado",
    tactical: "Táctica",
    technical: "Técnica",
    working_with_youngsters: "Trabajo con jóvenes",
    // Mentales
    authority: "Autoridad",
    determination: "Determinación",
    motivating: "Motivación",
    people_management: "Gestión de personas",
    // Conocimientos
    data_analysis: "Análisis de datos",
    judging_ability: "Valorar la calidad de jugadores",
    judging_potential: "Valorar el potencial de jugadores",
    judging_staff: "Valorar la calidad del personal",
    negotiating: "Negociación",
    tactical_knowledge: "Conocimiento táctico",
    // Médicos
    physiotherapy: "Fisioterapia",
    sports_science: "Ciencias del deporte",
  },

  staffAttributeNotes: {
    // Entrenamiento
    attacking: "Entrenamiento del juego de ataque.",
    defending: "Entrenamiento del juego defensivo.",
    fitness: "Entrenamiento físico: fuerza, velocidad y resistencia.",
    goalkeeping: "Entrenamiento de porteros.",
    possession: "Entrenamiento del juego con balón: pases y posesión.",
    set_pieces: "Entrenamiento de córneres, faltas y saques de banda.",
    tactical: "Entrenamiento de la táctica y la colocación del equipo.",
    technical: "Entrenamiento de la técnica con el balón.",
    working_with_youngsters: "Capacidad para entrenar a los jóvenes y hacerlos crecer.",
    // Mentales
    authority: "Capacidad para mantener la disciplina.",
    determination: "Empeño por triunfar. Se contagia a los jugadores.",
    motivating: "Capacidad para motivar a los jugadores, en los entrenamientos y antes de los partidos.",
    people_management: "Capacidad para tratar a los jugadores y mantenerlos contentos.",
    // Conocimientos
    data_analysis: "Capacidad para interpretar los datos de partidos y jugadores.",
    judging_ability: "Acierto al valorar la calidad actual de un jugador.",
    judging_potential: "Acierto al valorar el potencial de un jugador.",
    judging_staff: "Acierto al valorar la calidad del personal.",
    negotiating: "Calidad de los acuerdos en traspasos y contratos.",
    tactical_knowledge: "Conocimiento de tácticas y formaciones.",
    // Médicos
    physiotherapy: "Capacidad para tratar y prevenir lesiones.",
    sports_science: "Gestión de la forma física y del riesgo de lesión.",
  },

  personality: {
    adaptability: "Adaptabilidad",
    ambition: "Ambición",
    loyalty: "Lealtad",
    pressure: "Presión",
    professionalism: "Profesionalidad",
    sportsmanship: "Deportividad",
    temperament: "Temperamento",
    controversy: "Controversia",
  },

  personalityNotes: {
    adaptability: "Facilidad para adaptarse a un país nuevo.",
    ambition: "Ganas de llegar a lo más alto, y de cambiar de club para lograrlo.",
    loyalty: "Apego al club.",
    pressure: "Capacidad para aguantar la presión.",
    professionalism: "Seriedad en los entrenamientos y en el trabajo.",
    sportsmanship: "Juego limpio.",
    temperament: "Capacidad para mantener la calma cuando las cosas van mal.",
    controversy: "Tendencia a crear polémica en los medios.",
  },

  positions: {
    gk: "GK",
    sw: "SW",
    dl: "DL",
    dc: "DC",
    dr: "DR",
    dm: "DM",
    ml: "ML",
    mc: "MC",
    mr: "MR",
    aml: "AML",
    amc: "AMC",
    amr: "AMR",
    st: "ST",
    wbl: "WBL",
    wbr: "WBR",
  },

  clubFacilities: {
    training: "Entrenamiento",
    youth_facilities: "Instalaciones de cantera",
    youth_coaching: "Formación en la cantera",
    youth_recruitment: "Captación de cantera",
    corporate: "Corporativas",
  },

  nationStyle: {
    depth: "Profundidad",
    directness: "Juego directo",
    flamboyancy: "Vistosidad",
    flexibility: "Flexibilidad",
    free_roles: "Roles libres",
    marking: "Marcaje",
    offside: "Fuera de juego",
    pressing: "Presión",
    sitting_back: "Repliegue",
    tempo: "Ritmo",
    playmaker: "Uso del organizador",
    width: "Amplitud",
  },

  supporterTraits: {
    loyalty: "Lealtad",
    passion: "Pasión",
    patience: "Paciencia",
    affluence: "Poder adquisitivo",
    temperament: "Temperamento",
    expectations: "Expectativas",
  },

  supporterMix: {
    hardcore: "Incondicionales",
    core: "Habituales",
    family: "Familias",
    fair_weather: "Oportunistas",
    casual: "Ocasionales",
    other: "Otros",
  },

  jobs: {
    1: "Jugador",
    2: "Entrenador",
    4: "Presidente",
    6: "Directivo",
    8: "Consejero delegado",
    10: "Director de fútbol",
    12: "Fisioterapeuta",
    14: "Ojeador",
    16: "Mánager",
    20: "Segundo entrenador",
    22: "Entrenador de balón parado",
    24: "Director general",
    26: "Preparador físico",
    34: "Entrenador de porteros",
    38: "Médico jefe",
    40: "Jefe de ciencias del deporte",
    44: "Jefe de ojeadores",
    46: "Médico",
    48: "Científico deportivo",
    50: "Fisioterapeuta jefe",
    58: "Analista de captación",
    60: "Analista de rendimiento",
    62: "Analista de rendimiento jefe",
    64: "Director de cantera",
    66: "Propietario",
    70: "Presidente del club",
    86: "Gestor de cesiones",
    88: "Director técnico",
  },

  fields: {
    current_ability: "Habilidad actual",
    prestige: "Prestigio",
    min_age: "Edad mínima",
    max_age: "Edad máxima",
    min_games: "Partidos mínimos (%)",
    var: "Videoarbitraje",
    goal_line: "Tecnología de línea de gol",
    substitutions: "Cambios",
    potential_ability: "Habilidad potencial",
    height: "Altura (cm)",
    date_of_birth: "Fecha de nacimiento",
    asking_price: "Precio de venta",
    nation: "Nacionalidad",
    "reputation.home": "Reputación local",
    "reputation.current": "Reputación actual",
    "reputation.world": "Reputación mundial",
    "international.caps": "Partidos internacionales",
    "international.goals": "Goles internacionales",
    "international.u21_caps": "Partidos sub-21",
    "international.u21_goals": "Goles sub-21",
    condition: "Energía",
    match_sharpness: "Ritmo de competición",
    jadedness: "Fatiga",
    morale: "Moral",
    "contract.wage": "Salario semanal",
    "contract.loyalty_bonus": "Prima de fidelidad semanal",
    "contract.happiness": "Felicidad",
    "contract.playing_time_happiness": "Felicidad con los minutos",
    "contract.unhappiness": "Motivos de descontento",
    "contract.expires": "Fin de contrato",
    "contract.signed": "Firma del contrato",
    "contract.joined": "Incorporación al club",
    "loan.wage": "Salario pagado por el club receptor",
    "loan.ends": "Fin de la cesión",
    "loan.monthly_playing": "Cuota mensual de cesión si juega",
    "loan.monthly_unused": "Cuota mensual de cesión si no juega",
    "loan.future_fee": "Traspaso futuro de la cesión",
    "loan.fee_condition": "Condición del traspaso futuro",
    "loan.recall": "Cesión con repesca",
    "loan.cups": "Cesión permite jugar en copas",
    "loan.against_parent": "Cesión permite jugar contra su club",
    "loan.against_reserves": "Cesión permite jugar contra el filial",
    "loan.cannot_terminate": "Cesión sin rescisión anticipada",
    "buy_back.fee": "Precio de recompra",
    "buy_back.starts": "Inicio de la recompra",
    "buy_back.ends": "Fin de la recompra",
    "instalment.amount": "Plazo por mes",
    "instalment.months": "Meses de plazo restantes",
    "transfer.joins": "Se incorpora",
    future_transfer: "Traspaso pendiente",
    offer: "Oferta",
    loan: "Cesión",
    "contract.squad_number": "Dorsal",
    "contract.squad_status": "Estatus en la plantilla",
    "contract.transfer_listed": "Transferible",
    "contract.loan_listed": "Cedible",
    "contract.job": "Puesto",
    coaching_licence: "Licencia de entrenador",
    "formation.in_possession": "Con balón",
    "formation.out_of_possession": "Sin balón",
    "manager.unsackable": "Indespedible",
    "manager.registration_anytime": "Inscribir plantilla en cualquier momento",
    "tie.nationality": "Nacionalidad secundaria",
    "tie.trainedInNation": "Formado en el país",
    "tie.trainedAtClub": "Formado en el club",
    "preference.favouredClub": "Club favorito",
    "preference.dislikedClub": "Club que no soporta",
    "preference.favouredPerson": "Persona favorita",
    "preference.dislikedPerson": "Persona que no soporta",
    rival: "Rival",
    strength: "Intensidad",
    language: "Idioma",
    level: "Nivel",
    club: "Club",
    nationalTeam: "Selección",
    "nationalTeam.women": "Selección femenina",
    injuries: "Lesiones",
    injury: "Lesión",
    work_permit: "Permiso de trabajo",
    bans: "Sanciones",
    promise: "Promesa",
    cohesion: "Familiaridad con el club",
    tactics: "Familiaridad táctica",
    retirement: "Retirada",
    clause: "Cláusula del contrato",
    bonus: "Prima del contrato",
    "bonus.condition": "Condición de la prima",
    "clause.amount": "Importe de la cláusula",
    "clause.condition": "Condición de la cláusula",
    captain: "Capitán",
    vice_captain: "Vicecapitán",
    name: "Nombre",
    short_name: "Nombre corto",
    reputation: "Reputación",
    "facilities.training": "Instalaciones de entrenamiento",
    "facilities.youth_facilities": "Instalaciones de cantera",
    "facilities.youth_coaching": "Formación en la cantera",
    "facilities.youth_recruitment": "Captación de cantera",
    "facilities.corporate": "Instalaciones corporativas",
    "finance.balance": "Saldo",
    "finance.transfer_budget": "Presupuesto de fichajes",
    "finance.wage_budget": "Presupuesto salarial",
    "finance.total_wage_budget": "Presupuesto salarial total",
    "finance.ticket_price": "Precio medio de la entrada",
    "stadium.capacity": "Aforo del estadio",
    "stadium.seating": "Aforo con asientos",
    "stadium.used": "Aforo en uso",
    "stadium.expansion": "Aforo ampliable",
    "stadium.name": "Nombre del estadio",
    "stadium.ground": "Estadio",
    "info.season_tickets": "Abonos de temporada",
    "info.ownership": "Propiedad",
    "finance.benefactor": "Benefactor",
    population: "Población",
    dual_nationality: "Doble nacionalidad",
    naturalisation: "Años para nacionalizarse",
    youth_rating: "Valoración de cantera",
    "women.reputation": "Reputación femenina",
    "women.youth_rating": "Valoración de cantera femenina",
    game_importance: "Importancia del juego",
    attendance: "Asistencia",
    "women.game_importance": "Importancia del juego femenino",
    "women.attendance": "Asistencia femenina",
    points: "Puntos FIFA",
    "women.points": "Puntos FIFA femeninos",
  },

  profile: {
    close: "Cerrar perfil",
    sections: "Secciones",
    top: "Arriba",
    loading: "Cargando perfil…",
    resize: "Cambiar el ancho del panel del perfil",
    resizeHint: "Arrastra para cambiar el ancho. Doble clic para restablecerlo.",
    widen: "Ensanchar panel",
    usualWidth: "Restablecer el ancho del panel",
    none: "-",

    // Cabecera
    freeAgent: "Agente libre",
    born: "Nacimiento:",
    height: (cm) => `${cm} cm`,
    heightUnit: "cm",
    uid: "UID",
    currentAbility: "Habilidad actual",
    currentAbilityShort: "HA",
    potentialAbility: "Habilidad potencial",
    potentialAbilityShort: "HP",
    potentialRange: "Potencial fijado como un rango",
    suggestedAbility: (value) => `HA sugerida ${value}`,
    abilityOverMost: (value, most) => `Los atributos piden HA ${value}, el máximo es ${most}`,
    abilityAbovePotential: "La HA supera la HP",
    personalDetails: "Datos personales",
    fullNameLabel: "Nombre completo",
    heightLabel: "Altura",

    // Atributos
    technical: "Técnicos",
    goalkeeping: "Portero",
    mental: "Mentales",
    physical: "Físicos",
    hidden: "Ocultos",
    feet: "Pies",
    personality: "Personalidad",
    raw: (raw, scale = 100) => `valor interno ${raw} / ${scale}`,
    lowerIsBetter: "cuanto más bajo, mejor",
    age: (age) => `${age} años`,

    // Posiciones
    positions: "Posiciones",
    positionsSummary: (best) => `Valoraciones por posición: ${best}`,
    positionRatings: "Valoraciones por posición",
    positionTiers: {
      natural: "Natural",
      accomplished: "Hábil",
      competent: "Competente",
      unconvincing: "Poco convincente",
      ineffective: "Ineficaz",
    },
    positionTooltip: (position, rating, tier) => `${position} · ${rating} · ${tier}`,

    // Contrato
    contract: "Contrato",
    wage: "Salario semanal",
    converted: "Al cambio de FM",
    fmShowsWage: (amount) => `FM muestra ${amount}`,
    signed: "Firmado",
    expires: "Vence",
    loan: "Cesión",
    youthTrial: "Candidato juvenil",
    youthTrialClub: "Club",
    youthTrialStarted: "Día de la promoción",
    youthTrialDecideBy: "Decidir antes del",
    loanFrom: "Cedido por",
    loanWage: "Paga el club receptor por semana",
    loanStarts: "Inicio de la cesión",
    loanEnds: "Fin de la cesión",
    loanFutureFee: "Traspaso futuro",
    agreement: {
      playing: "Cuota mensual si juega",
      unused: "Cuota mensual si no juega",
      position: "Posición preferida",
      role: "Rol preferido",
      recall: "Puede ser repescado",
      cups: "Puede jugar en copas",
      againstParent: "Puede jugar contra su club",
      againstReserves: "Puede jugar contra el filial",
      barredAgainstParentInCups: "No puede jugar contra su club en copas",
      cannotTerminate: "Sin rescisión anticipada",
      condition: "Condición del pago",
      mandatory: "Obligatorio",
      optional: "Opcional",
      matches: (required: number, played: number) => `Tras ${required} partidos (${played} jugados)`,
      win: (name: string) => `Ganar ${name}`,
      avoidRelegation: (name: string) => `Evitar el descenso de ${name}`,
      qualify: (name: string) => `Clasificarse para ${name}`,
      roles: {
        0: "Carrilero avanzado",
        2: "Falso nueve",
        3: "Segundo delantero",
        6: "Carrilero interior",
        7: "Delantero de banda",
        10: "Extremo interior",
        11: "Centrocampista abierto",
        13: "Central abierto",
        14: "Lateral interior",
        15: "Portero clásico",
        16: "Central que se incorpora",
        18: "Centrocampista de canales",
        19: "Organizador de mediocampo",
        97: "Portero",
        98: "Defensa central",
        99: "Lateral",
        100: "Carrilero",
        101: "Pivote defensivo",
        102: "Centrocampista",
        103: "Centrocampista de banda",
        104: "Extremo",
        105: "Mediapunta",
        106: "Delantero retrasado",
        107: "Delantero centro",
        108: "Portero con toque",
        110: "Central avanzado",
        111: "Pivote organizador",
        112: "Centrocampista todoterreno",
        113: "Organizador adelantado",
        114: "Delantero objetivo",
        115: "Ariete",
        117: "Defensa con toque",
        118: "Delantero interior",
        120: "Central práctico",
        122: "Delantero de canales",
        123: "Rol libre",
        125: "Medio cierre",
      },
    },
    instalments: "Plazos",
    instalmentPayer: "Paga",
    instalmentReceiver: "Cobra",
    instalmentAmount: "Por mes",
    instalmentMonths: "Meses restantes",
    instalmentEvery: "Se paga cada",
    instalmentEveryMonths: (months: number) => `${months} meses`,
    instalmentAgreed: "Acordado",
    buyBack: "Recompra",
    buyBackClub: "Club con la opción",
    buyBackFee: "Precio",
    buyBackStarts: "Desde",
    buyBackEnds: "Hasta",
    futureTransfer: "Traspaso pendiente",
    futureClub: "Club",
    futureJoins: "Se incorpora",
    offers: "Ofertas",
    offerKind: { transfer: "Traspaso", loan: "Cesión", enquiry: "Consulta", trial: "Prueba", other: "Otra" },
    interest: "Clubes interesados",
    interestAdd: "Añadir club",
    interestRemove: "Quitar",
    offerWithdraw: "Retirar",
    offerReject: "Rechazar",
    offerKeep: "Mantenerla",
    offerPermanent: "No se puede deshacer.",
    workPermit: "Permiso de trabajo",
    permitActive: "Activo",
    permitEsc: (date: string) => `Plaza ESC desde el ${date}`,
    permitNone: "Ninguno",
    permitNotNeeded: "No necesario",
    requestPermit: "Solicitar permiso",
    permitNotIssued: "FM no ha concedido un permiso. Es posible que este jugador no lo necesite según las reglas actuales.",
    revokePermit: "Retirar",
    joined: "Incorporación",
    squadStatus: "Estatus en la plantilla",
    squadStatusName: (status) => SQUAD_STATUSES[status] ?? "Estatus desconocido",
    qualifications: "Titulación",
    formations: "Formaciones",
    tendencies: "Tendencias",
    tendencyName: (id) => TENDENCY_NAMES_ES[id] ?? `Tendencia ${id}`,
    tendencyNamed: (id) => TENDENCY_NAMES_ES[id] !== undefined,
    coachingLicence: "Licencia de entrenador",
    licenceName: (level: number): string =>
      ({
        1: "Licencia Continental Pro",
        2: "Licencia Continental A",
        3: "Licencia Continental B",
        4: "Licencia Continental C",
        5: "Licencia Nacional A",
        6: "Licencia Nacional B",
        7: "Licencia Nacional C",
      })[level] ?? "Ninguna",
    squadNumber: "Dorsal",
    transferListed: "Transferible",
    loanListed: "Cedible",

    // Trayectoria
    career: "Trayectoria",
    internationalCaps: "Partidos internacionales",
    internationalGoals: "Goles internacionales",
    u21Caps: "Partidos sub-21",
    u21Goals: "Goles sub-21",
    transferValue: "Valor base de traspaso",
    transferUnavailable: "No disponible",
    askingPrice: "Precio de venta",
    notSet: "Sin fijar",
    reputation: "Reputación",
    reputationHome: "Local",
    reputationCurrent: "Actual",
    reputationWorld: "Mundial",
    retirement: "Retirada",
    retires: "Prevé retirarse",
    preferences: "Afinidades",
    languages: "Idiomas",
    registration: "Plantilla de liga",
    registered: "Inscrito",
    notRegistered: "No inscrito",
    plans: "Objetivos del plan de carrera",
    planTargets: { club: "Club", continent: "Continente", nation: "País", competition: "Competición" },
    scoutingKnowledge: "Conocimiento de ojeo",
    /** How well a person speaks a language (0 to 10), in the words of FM's profile (see en.ts). */
    languageLevel: (level: number): string =>
      level >= 7 ? "Fluido" : level >= 5 ? "Bueno" : level >= 2 ? "Básico" : "No lo habla",
    languageLevelTitle: (level: number) => `${level}/10`,
    rivals: "Rivales",
    annualFee: "Cuota anual",
    linkStart: "Desde",
    linkedClubs: "Clubes afiliados",
    preferenceKinds: {
      favouredClub: "Clubes favoritos",
      dislikedClub: "Clubes que no soporta",
      favouredPerson: "Personas favoritas",
      dislikedPerson: "Personas que no soporta",
    },
    personTies: {
      father: "Padre",
      son: "Hijos",
      brother: "Hermanos",
      relative: "Familiares",
    },
    noRetirement: "El juego no ha previsto su retirada",
    keepPlaying: "Evitar la retirada",
    keepingPlaying: "Evitando…",
    keepPlayingTitle:
      "Cancela su retirada. Puedes deshacerlo en Cambios.",
    keepWorkingTitle: "Cancela su retirada. Puedes deshacerlo en Cambios.",
    playOnTitle: "Le da el rasgo de jugar todo el tiempo posible. Puedes deshacerlo en Cambios.",

    // Médico
    morale: (value) => `${value} / 20`,
    traits: "Características",
    noTraits: "Sin características",
    traitName: (bit) => TRAIT_NAMES_ES[bit] || "Característica desconocida",
    traitGroups: {
      movement: "Movimiento",
      passing: "Pase",
      finishing: "Definición",
      discipline: "Disciplina",
      defending: "Defensa",
      technique: "Técnica",
      career: "Carrera",
    },
    unhappiness: "Descontento",
    noUnhappiness: "Nada le hace estar descontento",
    removeUnhappiness: "Quitar todo",
    removingUnhappiness: "Quitando…",
    removeUnhappinessTitle: "Quita todos sus motivos de descontento y pone al máximo su moral y su felicidad.",
    inspire: "Motivar",
    inspireTitle: "Moral al máximo y sin motivos de descontento",
    concernSince: (date) => `desde el ${date}`,
    concernKind: (kind) => (kind === 1 ? "Preocupado" : kind === 2 ? "Interno" : ""),
    concernMotive: (motive) => CONCERN_MOTIVES_ES[motive] ?? "Motivo desconocido",
    clauses: "Primas y cláusulas",
    noClauses: "Sin primas ni cláusulas",
    loyaltyBonus: "Prima de fidelidad",
    happiness: "Felicidad",
    playingTimeHappiness: "Felicidad con los minutos",
    moodTitle: "De -100 a 100.",
    clauseName: (kind) => CLAUSE_NAMES_ES[kind] ?? "Cláusula desconocida",
    bonusPromotion: (name) => `Ascenso desde ${name}`,
    bonusLeaguePhase: (name) => `Alcanzar la fase de liga de la ${name}`,
    bonusWin: (name) => `Ganar ${name}`,
    bonusStay: (name) => `Evitar el descenso de ${name}`,
    bonusQualify: (name, league) => `Clasificarse para ${name} vía ${league}`,
    bonusConditions: {
      win: "Ganar",
      avoidRelegation: "Evitar el descenso",
      promotion: "Ascenso",
      leaguePhase: "Llegar a la fase de liga",
      qualify: "Clasificarse",
    },
    competitionBonus: (competition) => `Prima de ${competition ?? "competición desconocida"}`,
    clauseExpires: (date) => `vence el ${date}`,
    clauseExpiresAfter: (days) => `vence a los ${days} días`,
    clauseCondition: (kind, value) => {
      if (RELEASE_CLAUSES.has(kind)) {
        return null;
      }
      if (PERCENT_CLAUSES.has(kind)) {
        return `${value} %`;
      }
      switch (kind) {
        case 10:
          return value === 1 ? "1 gol" : `${format(value)} goles`;
        case 40:
          return value === 1 ? "1 asistencia" : `${format(value)} asistencias`;
        case 41:
          return `${format(value)} goles y asistencias`;
        case 11:
        case 13:
          return value === 1 ? "1 partido de liga" : `${format(value)} partidos de liga`;
        case 19:
          return value === 1 ? "1 partido internacional" : `${format(value)} partidos internacionales`;
        case 22:
          return value === 1 ? "1 año" : `${format(value)} años`;
        default:
          return String(value);
      }
    },
    moraleTitle: "10 es satisfecho. Desde 15, extremadamente feliz.",
    jaded: "Saturado",
    jadednessTitle: (stored) => `Valor ${stored}. Saturado por encima de 400, totalmente descansado en -500.`,
    noInjuries: "Sin lesiones",
    unknownInjury: "Lesión desconocida",
    unknownClub: "Club desconocido",
    unknownNation: "País desconocido",
    unknownPerson: "Persona desconocida",
    unknownName: "Desconocido",
    injuryStarted: (date) => `Desde el ${date}`,
    injuryBack: (dates) => `Regreso previsto: ${dates}`,
    heal: "Curar",
    healTitle: "Curar todas sus lesiones y recuperar su forma física",
    addInjury: "Añadir lesión",
    injuryKind: "Lesión",
    noBans: "Sin sanciones",
    banMatches: (matches) => (matches === 1 ? "1 partido" : `${format(matches)} partidos`),
    banStarted: (date) => `Desde el ${date}`,
    liftBans: "Levantar",
    liftBansTitle: "Levantar todas sus sanciones",
    promises: "Promesas",
    formationName: (id) => id === 0 ? "Ninguna" : knownFormationName(id) ?? "Formación desconocida",
    promiseName: (id) => PROMISE_NAMES_ES[id] ?? "Promesa desconocida",
    promiseMade: (date) => `Hecha el ${date}`,
    promiseDue: (date) => `Vence el ${date}`,
    promiseEnded: (date) => `Terminó el ${date}`,
    closePromise: "Cerrar",
    closePromiseTitle: "Terminar esta promesa sin que cuente en su contra",

    // Sobre los atributos, mientras se lee el perfil
    actions: "Acciones",
    tabsLabel: "Secciones del jugador",
    tabs: {
      attributes: "Atributos",
      mood: "Moral",
      contract: "Contrato",
      medical: "Médico",
      career: "Trayectoria",
      scout: "Ojeo",
    },
    staffTabsLabel: "Secciones del empleado",
    staffTabs: { attributes: "Atributos", contract: "Contrato", career: "Trayectoria" },
    statusLabel: "Estado",
    injured: "Lesionado",
    banned: "Sancionado",
    concerns: (count: number) => (count === 1 ? "1 queja" : `${format(count)} quejas`),
    contractTo: (date: string) => `Contrato hasta ${date}`,
    moraleAndHappiness: "Moral y felicidad",
    fitness: "Forma física",
    international: "Internacional",
    noPromises: "Sin promesas",
    promisesUnavailable: "No disponible en esta versión de FM",
    noContract: "Sin contrato",
    setAttributes: "Poner todos los atributos en",
    setAttributesButton: "Aplicar",
    setAttributesDone: (count, level) =>
      count === 0
        ? "Todos sus atributos ya tienen ese valor"
        : `${count === 1 ? "1 cambio escrito" : `${format(count)} cambios escritos`}. La propensión a lesiones y el ` +
          `juego sucio quedan en ${21 - level}${level === 20 ? "; HA y HP, en 200" : ""}.`,
    setAttributesUndone: (count) =>
      count === 0 ? "No se ha deshecho nada" : count === 1 ? "1 cambio deshecho" : `${format(count)} cambios deshechos`,
    undoSetAttributes: "Deshacer",
    undoSetAttributesTitle: "Recuperar sus atributos anteriores",
    freezeAttributes: "Congelar los atributos",
    freezeAttributesNote: "Sus atributos no pueden bajar mientras FM Lens esté conectado.",

    // Personal
    you: "Tú",
    youTitle: "El mánager que controlas en esta partida",
    id: "ID",
    job: "Puesto",
    changeJob: "Cambiar de puesto",
    changeJobTitle: "Cambiar su puesto",
    newJob: "Nuevo puesto",
    applyJob: "Aplicar",
    cancelJob: "Cancelar",
    jobPermanent: "No se puede deshacer.",
    unemployed: "Sin empleo",
    nationalTeam: (nation, ageLimit, women) =>
      `${nation}${women ? " femenina" : ""}${ageLimit === null ? "" : ` sub-${ageLimit}`}`,
    coaching: "Entrenamiento",
    knowledge: "Conocimientos",
    medical: "Médico",
    playerCoach: (job) => `${job} (jugador-entrenador)`,
    unknownJob: "Puesto desconocido",
  },

  playerList: {
    nav: "Jugadores",
    count: (total) => entityCount("player", total),
    search: "Buscar jugadores por nombre o UID",
    summary: (total, shown, sorted) => {
      const count = entityCount("player", total);
      if (total <= shown) {
        return count;
      }
      return sorted === null
        ? `${count}, se muestran los ${shown} mejores por habilidad actual`
        : `${count}, se muestran los ${shown} primeros por ${sorted.by}, en orden ` +
            (sorted.ascending ? "ascendente" : "descendente");
    },
    empty: (query, filtered) => {
      if (query === "") {
        return filtered ? "Ningún jugador coincide con estos filtros." : "No se han encontrado jugadores.";
      }
      return filtered
        ? `Ningún jugador coincide con «${query}» con estos filtros.`
        : `Ningún jugador coincide con «${query}».`;
    },
    columns: {
      name: "Nombre",
      age: "Edad",
      positions: "Posiciones",
      nation: "País",
      club: "Club",
      contractExpires: "Contrato",
      born: "Nacimiento",
      currentAbility: "HA",
      potentialAbility: "HP",
      value: "Valor",
      wage: "Salario",
      reputation: "Reputación",
      uid: "UID",
      similarity: "Parecido",
      development: "Des.",
      progress: "Progreso",
    },
    sortBy: (by) => `Ordenar por ${by}`,
    sortNames: {
      currentAbility: "habilidad actual",
      potentialAbility: "habilidad potencial",
      age: "edad",
      name: "nombre",
      nation: "país",
      club: "club",
      contractExpires: "fin de contrato",
      value: "valor",
      wage: "salario",
      reputation: "reputación",
      similarity: "parecido",
      development: "desarrollo",
      progress: "progreso",
    },
    columnChooser: {
      button: "Columnas",
      title: "Columnas",
      attributes: "Columnas de atributos",
      full: (max) => `Hasta ${max} columnas de atributos.`,
      reset: "Restablecer",
      done: "Listo",
    },
    filters: {
      toggle: "Filtros",
      toggleActive: (count) => (count === 1 ? "Filtros, 1 activo" : `Filtros, ${count} activos`),
      clear: "Borrar",
      any: "Cualquiera",
      position: "Posición",
      age: "Edad",
      minAge: "Edad mínima",
      maxAge: "Edad máxima",
      minPlaceholder: "Mín.",
      maxPlaceholder: "Máx.",
      sectionLabel: "Categoría de filtros",
      sections: { player: "Jugador", contract: "Contrato", ability: "Calidad y roles", development: "Desarrollo" },
      minCurrentAbilityTitle: "Habilidad actual mínima",
      minPotentialAbilityTitle: "Habilidad potencial mínima",
      nation: "Nacionalidad",
      club: "Club",
      freeAgentsOnly: "Solo agentes libres",
      contractEndsBy: "Contrato hasta",
      transferListedOnly: "Solo transferibles",
      loanListedOnly: "Solo cedibles",
      maxCurrentAbilityTitle: "Habilidad actual máxima",
      maxPotentialAbilityTitle: "Habilidad potencial máxima",
      height: "Altura (cm)",
      minHeight: "Altura mínima",
      maxHeight: "Altura máxima",
      wage: "Salario/sem.",
      minWage: "Salario mínimo",
      maxWage: "Salario máximo",
      value: "Valor base",
      minValue: "Valor mínimo",
      maxValue: "Valor máximo",
      reputation: "Reputación",
      minReputation: "Reputación mínima",
      maxReputation: "Reputación máxima",
      trait: "Característica",
      league: "Liga",
      basedIn: "País del club",
      minDevelopment: "Probabilidad mín. de quedar a 7 puntos del potencial o menos (%)",
      minDevelopmentTitle: "Probabilidad mínima, en porcentaje, de quedar a 7 o menos de su potencial",
      minProgress: "Ritmo de progreso mín.",
      stars: (halfStars) => `${"★".repeat(Math.floor(halfStars / 2))}${halfStars % 2 ? "½" : ""}`,
      potentialAttributes: "Atributos potenciales",
      potentialChip: (name, range) => `${name} en su máximo: ${range}`,
      roles: {
        heading: "Roles",
        role: "Rol",
        pick: "Elige un rol",
        min: (name) => (name ? `Valoración mín. como ${name}` : "Valoración mín."),
        add: "Añadir rol",
        remove: (name) => (name ? `Quitar ${name}` : "Quitar esta fila"),
      },
      chips: "Filtros activos",
      removeChip: (label: string) => `Quitar ${label}`,
      attributes: {
        heading: "Atributos",
        attribute: "Atributo",
        pick: "Elige un atributo",
        min: (name) => (name ? `${name}: mínimo` : "Mínimo"),
        max: (name) => (name ? `${name}: máximo` : "Máximo"),
        add: "Añadir atributo",
        remove: (name) => (name ? `Quitar ${name}` : "Quitar esta fila"),
      },
      saved: {
        save: "Guardar",
        saveTitle: "Guardar estos filtros y el orden",
        name: "Nombre del filtro guardado",
        namePlaceholder: "Nombre del filtro",
        ok: "Aceptar",
        cancel: "Cancelar",
        select: "Filtros guardados",
        delete: "Eliminar",
        deleteTitle: (name) => `Eliminar el filtro guardado: ${name}`,
        replaceQuestion: (name) => `Ya hay un filtro guardado llamado «${name}». ¿Reemplazarlo?`,
        replace: "Reemplazar",
        full: (max) =>
          `Se pueden guardar hasta ${max} filtros. Elimina uno antes, o usa el nombre de un filtro guardado para ` +
          "reemplazarlo.",
      },
    },
  },

  /** The select that ranks the player and staff lists for a job, and the column of how well each row fits. */
  bestFor: {
    label: "Mejor para",
    /** The column: a score out of 100. */
    fit: "Ajuste",
    /** The column as the hover text of its header names it, after `playerList.sortBy`. */
    fitName: "ajuste",
    /** Beside the select of a ranked list: who fits best at the user's club, and the score. */
    yours: (name, score) => `Tu mejor: ${name} ${score}`,
    /** What the mark on a fit says: it is better than the best at the user's club. */
    better: "Supera a tu mejor",
  },
  scout: {
    roleGroups: { goalkeepers: "Porteros", defenders: "Defensas", midfielders: "Centrocampistas", forwards: "Delanteros" },
    duties: { defend: "Defensa", support: "Apoyo", attack: "Ataque" },
    dutyShort: { defend: "D", support: "Ap", attack: "At" },
    roleLabel: (role, duty) => `${role} (${duty})`,
    roles: {
      goalkeeper: { name: "Portero", short: "POR" },
      sweeper_keeper: { name: "Portero líbero", short: "PL" },
      central_defender: { name: "Defensa central", short: "DFC" },
      stopper: { name: "Central de marcaje", short: "CM" },
      covering_defender: { name: "Central de cobertura", short: "CC" },
      ball_playing_defender: { name: "Central con salida de balón", short: "CSB" },
      no_nonsense_defender: { name: "Central contundente", short: "CCO" },
      full_back: { name: "Lateral", short: "LAT" },
      wing_back: { name: "Carrilero lateral", short: "CL" },
      inverted_wing_back: { name: "Lateral invertido", short: "LI" },
      complete_wing_back: { name: "Lateral completo", short: "LC" },
      defensive_midfielder: { name: "Mediocentro defensivo", short: "MCD" },
      anchor: { name: "Ancla", short: "ANC" },
      half_back: { name: "Medio retrasado", short: "MR" },
      ball_winning_midfielder: { name: "Recuperador", short: "REC" },
      deep_lying_playmaker: { name: "Organizador retrasado", short: "OR" },
      regista: { name: "Regista", short: "REG" },
      roaming_playmaker: { name: "Organizador itinerante", short: "OI" },
      segundo_volante: { name: "Segundo volante", short: "SV" },
      central_midfielder: { name: "Centrocampista", short: "MC" },
      box_to_box_midfielder: { name: "Centrocampista todoterreno", short: "CTT" },
      mezzala: { name: "Mezzala", short: "MEZ" },
      carrilero: { name: "Carrilero", short: "CAR" },
      advanced_playmaker: { name: "Organizador adelantado", short: "OA" },
      wide_midfielder: { name: "Centrocampista de banda", short: "CB" },
      defensive_winger: { name: "Extremo defensivo", short: "ED" },
      winger: { name: "Extremo", short: "EXT" },
      inverted_winger: { name: "Extremo invertido", short: "EI" },
      inside_forward: { name: "Delantero interior", short: "DI" },
      raumdeuter: { name: "Raumdeuter", short: "RAU" },
      wide_target_forward: { name: "Delantero de referencia en banda", short: "DRB" },
      attacking_midfielder: { name: "Mediapunta", short: "MP" },
      enganche: { name: "Enganche", short: "ENG" },
      shadow_striker: { name: "Segundo delantero", short: "SD" },
      trequartista: { name: "Trequartista", short: "TRQ" },
      advanced_forward: { name: "Delantero avanzado", short: "DA" },
      poacher: { name: "Cazagoles", short: "CZG" },
      target_forward: { name: "Delantero de referencia", short: "DR" },
      deep_lying_forward: { name: "Delantero retrasado", short: "DRT" },
      false_nine: { name: "Falso nueve", short: "F9" },
      complete_forward: { name: "Delantero completo", short: "DCO" },
      pressing_forward: { name: "Delantero de presión", short: "DP" },
    },
    columnTitles: {
      similarity: "Cuánto se le parece, de 0 a 100",
      development: "Probabilidad de quedar a 7 o menos de su potencial",
      progress: "Habilidad que se espera que gane en dos años",
    },
    starsLabel: (halfStars) => `${format(halfStars / 2)} de 5 estrellas`,
    similar: {
      like: (name) => `Como ${name}`,
      today: "Hoy",
      peak: "En su mejor momento",
      when: "Comparado",
      stop: "Dejar de comparar",
    },
    report: {
      development: "Desarrollo",
      chance: "Alcanza su potencial",
      chanceTitle: "Probabilidad de que su habilidad actual quede a 7 o menos de su potencial durante su carrera",
      progress: "Progreso",
      gain: (points) => `+${format(points)} de habilidad en dos años`,
      potential: "Habilidad potencial",
      roles: "Mejores roles",
      role: "Rol",
      today: "Hoy",
      peak: "Máximo",
      attributes: "Atributos potenciales",
      findSimilar: "Buscar parecidos",
      similarToday: "Tal como es hoy",
      similarPeak: "En su mejor momento",
      careers: "Tus otras partidas",
      careersReading: "Leyendo tus partidas…",
      noCareers: "Aún no aparece en tus otras partidas.",
      career: (manager, club) => (club ? `${manager}, ${club}` : manager),
      year: "Año",
      age: "Edad",
      failed: (reason) => `No se pudo calcular el informe: ${reason}`,
    },
    top: {
      nav: "Mejores jugadores",
      search: "Buscar en la lista",
      kind: "Lista",
      best: "Los mejores",
      promising: "Los más prometedores",
      game: "Fútbol",
      men: "Masculino",
      women: "Femenino",
      where: "Dónde",
      world: "Mundo",
      continents: "Continentes",
      nations: "Países",
      division: "División",
      allDivisions: "Todas",
      rank: "#",
      summary: (total) => `${format(total)} ${total === 1 ? "jugador" : "jugadores"}`,
      empty: (query) => (query === "" ? "No hay jugadores aquí." : `Ningún jugador coincide con «${query}».`),
    },
  },

  staffList: {
    nav: "Personal",
    count: (total) => entityCount("staff", total),
    search: "Buscar personal por nombre o ID",
    summary: (total, shown) =>
      total > shown
        ? `${entityCount("staff", total)}, se muestran los ${shown} mejores por habilidad actual`
        : entityCount("staff", total),
    empty: (query, filtered) => {
      if (query === "") {
        return filtered ? "Ningún empleado coincide con estos filtros." : "No se ha encontrado personal.";
      }
      return filtered
        ? `Ningún empleado coincide con «${query}» con estos filtros.`
        : `Ningún empleado coincide con «${query}».`;
    },
    columns: {
      name: "Nombre",
      age: "Edad",
      job: "Puesto",
      club: "Club",
      nation: "País",
      born: "Nacimiento",
      currentAbility: "HA",
      potentialAbility: "HP",
      id: "ID",
    },
    filters: {
      job: "Puesto",
      anyJob: "Cualquiera",
      unemployedOnly: "Solo sin empleo",
      humanOnly: "Solo tú",
      age: "Edad",
      minAge: "Edad mínima",
      maxAge: "Edad máxima",
      minPlaceholder: "Mín.",
      maxPlaceholder: "Máx.",
      nation: "País",
      club: "Club",
    },
  },

  clubProfile: {
    kits: "Equipaciones",
    kitNames: { home: "Local", away: "Visitante", third: "Tercera" },
    kitParts: { shirt: "Camiseta", shorts: "Pantalón", socks: "Medias" },
    // Cabecera
    womensClub: "Club femenino",
    founded: (year) => `Fundado en ${year}`,
    reputationShort: "REP",
    reputationTitle: "Reputación",

    tabsLabel: "Secciones del club",
    tabs: { overview: "Resumen", squad: "Plantilla", staff: "Personal" },
    squadLocked: "Termina de editar para abrir la plantilla",
    staffLocked: "Termina de editar para abrir el personal",
    staffLoading: "Cargando personal…",
    noStaff: "Este club no tiene personal.",
    staffTableLabel: (club, team) => `Personal de ${club}, ${team}`,

    facilities: "Instalaciones",

    // Afición
    supporters: "Afición",
    supporterMix: "Tipos de aficionados",
    percent: (value) => `${percents.format(value)} %`,
    mixTooltip: (kind, percent) => `${kind} · ${percent}`,

    // Finanzas
    finances: "Finanzas",
    balance: "Saldo",
    transferBudget: "Presupuesto de fichajes",
    wageBudget: "Presupuesto salarial usado",
    totalWageBudget: "Presupuesto salarial total",
    ticketPrice: "Precio medio de la entrada",
    perWeek: "/sem.",
    noFinances: "FM solo lleva las finanzas de los clubes de ligas jugables.",
    freeze: "Congelar el dinero",
    freezeNote:
      "El saldo y el presupuesto de fichajes no pueden bajar, y el precio de las entradas se mantiene, mientras FM Lens esté conectado.",
    protect: "Proteger la plantilla",
    protectNote:
      "Las lesiones, las sanciones y el descontento se eliminan en cuanto aparecen, mientras FM Lens esté conectado.",

    // Estadio
    stadium: "Estadio",
    capacity: "Aforo",
    seating: "Con asientos",
    used: "En uso",
    usedAll: "Todo",
    usedTitle: "La parte del aforo que deja usar el juego. 0 significa todo.",
    expansion: "Ampliable hasta",
    owner: "Propietario",
    noStadium: "No se ha podido leer el estadio de este club.",
    groundClubs: "Clubes que juegan aquí",
    moveGround: "Mudarse al estadio de otro club",
    stadiumName: "Nombre",
    debts: "Deudas",
    debtKinds: { 1: "Préstamo bancario" } as Record<number, string>,
    debtOther: "Préstamo",
    debtFields: { amount: "Prestado", monthly: "Pago mensual", interest: "Interés al mes", ends: "Termina" },
    debtStarted: "Inicio",

    // Datos del club
    info: "Datos del club",
    seasonTickets: "Abonos de temporada",
    socialMedia: "Seguidores en redes sociales",
    benefactor: "Benefactor",
    /** By FM's code, from 0. */
    benefactorKinds: [
      "Ninguno",
      "Principal: dinero para gastar",
      "Discreto: fuerte en su nivel",
      "Garante: cubre las pérdidas",
    ] as readonly string[],
    ownership: "Propiedad",
    ownershipKinds: [
      "Sociedad privada",
      "Sociedad cotizada",
      "De los socios, con elecciones",
      "De los socios, sin elecciones",
      "Consorcio, privado",
      "Consorcio, cotizado",
      "Sociedad cotizada de los socios, con elecciones",
      "Sociedad cotizada de los socios, sin elecciones",
    ],

    // Ingresos
    staffPlaces: {
      title: "Plazas del primer equipo",
      held: (count: number) => `${count} ahora`,
      extra: "más",
      roles: {
        coaches: "Entrenadores",
        performance: "Analistas de rendimiento",
        scouts: "Ojeadores",
        recruitment: "Analistas de fichajes",
        physios: "Fisioterapeutas",
        sports: "Científicos deportivos",
      },
    },
    vision: {
      "11": "Premier League",
      "1301394": "Liga de Campeones de la UEFA",
      "1301426": "FA Cup",
      "1301427": "Carabao Cup",
      "1301428": "Community Shield",
      priority: "Prioridad",
      competitions: "Objetivos de competición",
      goal: "Objetivo",
      win: "Ganar",
      topHalf: "Mitad superior",
      midTable: "Mitad de tabla",
      avoid: "Evitar el descenso",
      attempt: "Intentar evitar el descenso",
      challengeFA: "Luchar por la FA Cup",
      challenge: "Luchar por el título",
      latter: "Llegar a las últimas rondas",
      compete: "Ser competitivo",
      favoured: "Favorable",
      preferred: "Preferido",
      desired: "Deseado",
      required: "Obligatorio",
      title: "Visión del club",
      future: "Fichajes de futuro menores de",
      firstTeam: "Fichajes del primer equipo menores de",
      oneYear: "Contratos de un año para mayores de",
      twoYears: "Contratos de dos años para mayores de",
      minimum: "Contrato mínimo del primer equipo (años)",
      change: "Cambiar",
      achieved: "Cumplido",
      failed: "No cumplido",
      remove: "Eliminar",
      add: "Añadir objetivo",
      confirm: (what, name) => `${what}: ${name}. No se puede deshacer.`,
      go: "Confirmar",
      cancel: "Cancelar",
    },
    loans: {
      title: "Préstamos del club",
      bank: "Préstamo bancario",
      other: "Préstamo",
      principal: "Importe original",
      monthly: "Pago mensual",
      start: "Fecha de inicio",
    },
    sponsorships: {
      title: "Patrocinios",
      annual: "Por temporada",
      total: "Total",
      expires: "Vencimiento",
      other: "Otro",
      add: "Añadir patrocinio",
      remove: "Quitar",
      kinds: {
        1: "Camiseta principal",
        3: "Estadio",
        4: "General",
        7: "Socios del club",
        16: "Competición continental",
        19: "Manga",
        22: "Fabricante de equipaciones",
      },
    },
    links: {
      add: "Añadir afiliación",
      remove: "Quitar",
      role: "Papel",
      senior: "Club principal",
      feeder: "Club filial",
      loans: "Cesión de jugadores",
      firstOption: "Primera opción sobre jugadores",
      ends: "Termina",
    },
    incomeThisSeason: "Ingresos de esta temporada",
    incomeLastSeason: "Ingresos de la temporada pasada",
    incomeSources: {
      gate_receipts: "Taquilla",
      season_tickets: "Abonos de temporada",
      tv: "Derechos de TV",
      merchandising: "Merchandising",
      players_sold: "Venta de jugadores",
      prize_money: "Premios",
      interest: "Intereses",
      sponsorship: "Patrocinio",
      match_day: "Ingresos de día de partido",
      grants: "Subvenciones",
      fundraising: "Recaudación de fondos",
      other: "Otros",
      corporate: "Instalaciones corporativas",
      loans: "Ingresos por cesiones",
    },
  },

  clubList: {
    nav: "Clubes",
    count: (total) => entityCount("club", total),
    search: "Buscar clubes por nombre o UID",
    summary: (total, shown) =>
      total > shown
        ? `${entityCount("club", total)}, se muestran los ${shown} primeros por reputación`
        : entityCount("club", total),
    empty: (query, filtered) => {
      if (query === "") {
        return filtered ? "Ningún club coincide con estos filtros." : "No se han encontrado clubes.";
      }
      return filtered
        ? `Ningún club coincide con «${query}» con estos filtros.`
        : `Ningún club coincide con «${query}».`;
    },
    women: "Femenino",
    columns: {
      name: "Nombre",
      reputation: "Reputación",
      founded: "Fundación",
      uid: "UID",
    },
    filters: {
      kind: "Clubes que mostrar",
      all: "Todos los clubes",
      men: "Clubes masculinos",
      women: "Clubes femeninos",
      reputation: "Reputación",
      minReputation: "Reputación mínima",
      maxReputation: "Reputación máxima",
      minPlaceholder: "Mín.",
      maxPlaceholder: "Máx.",
      founded: "Fundación",
      foundedFrom: "Fundado desde",
      foundedTo: "Fundado hasta",
      yearPlaceholder: "Año",
    },
  },

  officialList: {
    nav: "Árbitros",
    search: "Buscar árbitros por nombre o UID",
    summary: (total, shown) => {
      const count = total === 1 ? "1 árbitro" : `${format(total)} árbitros`;
      return total > shown ? `${count}, los ${shown} de más calidad` : count;
    },
    empty: (query, filtered) => {
      if (query === "" && !filtered) {
        return "No se han podido leer los árbitros en esta versión de FM.";
      }
      if (query === "") {
        return "Ningún árbitro coincide con estos filtros.";
      }
      return filtered
        ? `Ningún árbitro coincide con «${query}» con estos filtros.`
        : `Ningún árbitro coincide con «${query}».`;
    },
    columns: { name: "Nombre", nation: "País", age: "Edad", ca: "HA", pa: "HP", reputation: "Reputación", uid: "UID" },
    filters: {
      age: "Edad",
      minAge: "Edad mínima",
      maxAge: "Edad máxima",
      nation: "País",
    },
    reputation: "Reputación",
    attributes: "Arbitraje",
    attributeNames: {
      allowing_flow: "Dejar seguir el juego",
      discipline: "Disciplina",
      important_matches: "Partidos importantes",
      pressure: "Presión",
      refereeing: "Arbitraje",
      running_line: "Trabajo en la banda",
      time_keeping: "Control del tiempo",
    } as Record<string, string>,
  },

  competitionList: {
    nav: "Competiciones",
    search: "Buscar competiciones por nombre o UID",
    summary: (total, shown) => {
      const count = total === 1 ? "1 competición" : `${format(total)} competiciones`;
      return total > shown ? `${count}, las ${shown} de más reputación` : count;
    },
    empty: (query, filtered) => {
      if (query === "" && !filtered) {
        return "No se han podido leer las competiciones en esta versión de FM.";
      }
      if (query === "") {
        return "Ninguna competición coincide con estos filtros.";
      }
      return filtered
        ? `Ninguna competición coincide con «${query}» con estos filtros.`
        : `Ninguna competición coincide con «${query}».`;
    },
    columns: { name: "Nombre", nation: "País", continent: "Continente", reputation: "Reputación", uid: "UID" },
    filters: {
      kind: "Competiciones que mostrar",
      all: "Todas",
      men: "Masculino",
      women: "Femenino",
      nation: "País",
      continent: "Continente",
      reputation: "Reputación",
      minReputation: "Reputación mínima",
      maxReputation: "Reputación máxima",
    },
    shortName: "Nombre corto",
    reputation: "Reputación",
    women: "Femenino",
    rules: "Reglas",
    ruleNames: {
      level: "Nivel",
      max_squad_size: "Tamaño máximo de plantilla",
      min_squad_size: "Tamaño mínimo de plantilla",
      recommended_squad_size: "Tamaño de plantilla recomendado",
      max_prelim_squad_size: "Máximo en la lista preliminar",
      min_foreign_players: "Mínimo de extranjeros",
      max_foreign_players: "Máximo de extranjeros",
      foreign_trialists_can_play: "Pueden jugar extranjeros a prueba",
      subs_allowed: "Cambios permitidos",
      max_subs: "Suplentes convocados",
      extended_injury_time: "Tiempo añadido ampliado",
      daylight_offside_rule: "Fuera de juego con luz",
      yellow_cards_for_fine: "Amarillas para una multa",
      min_games_for_medal: "Partidos para una medalla",
      uses_var: "Videoarbitraje",
      uses_goal_line: "Tecnología de línea de gol",
      number_of_medals: "Medallas",
      min_stadium_capacity: "Aforo mínimo del estadio",
      min_stadium_seating: "Asientos mínimos del estadio",
      requires_grass_pitch: "Exige césped natural",
      requires_undersoil_heating: "Exige calefacción bajo el césped",
    },
  },

  awardList: {
    nav: "Premios",
    search: "Buscar premios por nombre, competición o UID",
    summary: (total, shown) => {
      const count = total === 1 ? "1 premio" : `${format(total)} premios`;
      return total > shown ? `${count}, los ${shown} de más prestigio` : count;
    },
    empty: (query, filtered) => {
      if (query === "" && !filtered) {
        return "No se han podido leer los premios en esta versión de FM.";
      }
      if (query === "") {
        return "Ningún premio coincide con estos filtros.";
      }
      return filtered
        ? `Ningún premio coincide con «${query}» con estos filtros.`
        : `Ningún premio coincide con «${query}».`;
    },
    columns: { name: "Nombre", competition: "Competición", nation: "País", prestige: "Prestigio", uid: "UID" },
    filters: {
      kind: "Premios que mostrar",
      all: "Todos",
      men: "Masculino",
      women: "Femenino",
      nation: "País",
      recipients: "Para",
      anyone: "Cualquiera",
      prestige: "Prestigio",
      minPrestige: "Prestigio mínimo",
      maxPrestige: "Prestigio máximo",
    },
    competition: "Competición",
    prestige: "Prestigio",
    period: "Se entrega",
    periodName: (code) =>
      ({
        1: "Cada semana",
        2: "Cada mes",
        3: "Cada temporada",
        4: "Al final de la competición",
        5: "Cada año natural",
        6: "Cada año",
        7: "Cada jornada",
      })[code] ?? null,
    recipients: "Para",
    recipientName: (code) => ({ 1: "Un jugador", 2: "Un entrenador", 7: "Un equipo de jugadores" })[code] ?? null,
    goalkeepersOnly: "Solo porteros",
    minAge: "Edad mínima",
    maxAge: "Edad máxima",
    minGames: "Partidos mínimos",
    share: (percent) => `${percent} %`,
    women: "Femenino",
  },

  stadiumList: {
    nav: "Estadios",
    search: "Buscar estadios por nombre o club",
    summary: (total, shown) => {
      const count = total === 1 ? "1 estadio" : `${format(total)} estadios`;
      return total > shown ? `${count}, se muestran los primeros ${shown} por aforo` : count;
    },
    empty: (query, filtered) => {
      if (query === "" && !filtered) {
        return "No se ha podido leer ningún estadio.";
      }
      if (query === "") {
        return "Ningún estadio coincide con estos filtros.";
      }
      return filtered
        ? `Ningún estadio coincide con «${query}» con estos filtros.`
        : `Ningún estadio coincide con «${query}».`;
    },
    columns: {
      name: "Estadio",
      club: "Club",
      capacity: "Aforo",
      seating: "Sentados",
      expansion: "Puede crecer hasta",
    },
    /** The clubs that play at a stadium, in its profile. */
    clubs: "Clubes",
    filters: {
      sharedOnly: "Solo estadios compartidos",
      kind: "Estadios que mostrar",
      all: "Todos",
      men: "Masculino",
      women: "Femenino",
      capacity: "Aforo",
      minCapacity: "Aforo mínimo",
      maxCapacity: "Aforo máximo",
      minPlaceholder: "Mín.",
      maxPlaceholder: "Máx.",
    },
  },

  nationList: {
    nav: "Países",
    search: "Buscar países por nombre",
    summary: (total, shown) => {
      const count = total === 1 ? "1 país" : `${format(total)} países`;
      return total > shown ? `${count}, se muestran los primeros ${shown}` : count;
    },
    empty: (query, filtered) => {
      if (query === "") {
        return filtered ? "Ningún país coincide con estos filtros." : "No se han encontrado países.";
      }
      return filtered
        ? `Ningún país coincide con «${query}» con estos filtros.`
        : `Ningún país coincide con «${query}».`;
    },
    columns: { name: "País", continent: "Continente", uid: "UID" },
    filters: {
      continent: "Continente",
    },
    uid: "UID",
    noUid: "Sin UID",
    nation: "País",
    capital: "Capital",
    population: "Población",
    languages: "Idiomas",
    dualNationality: "Doble nacionalidad",
    allowed: "Permitida",
    notAllowed: "No permitida",
    naturalisation: "Años para nacionalizarse",
    never: "Nunca",
    fifa: "FIFA",
    ranking: "Ranking mundial",
    points: "Puntos",
    founded: "Federación fundada",
    joinedFifa: "Ingreso en la FIFA",
    joinedContinental: "Ingreso en la confederación",
    youthRating: "Valoración de cantera",
    gameImportance: "Importancia del juego",
    attendance: "Asistencia",
    women: "Fútbol femenino",
    style: "Estilo",
    womenStyle: "Estilo femenino",
    teamName: (ageLimit) => (ageLimit === null ? "Selección absoluta" : `Sub-${ageLimit}`),
    womenTeamName: (ageLimit) => (ageLimit === null ? "Selección femenina absoluta" : `Femenina sub-${ageLimit}`),
    manager: "Seleccionador",
    captain: "Capitán",
    viceCaptain: "Segundo capitán",
    reputation: "Reputación",
    squad: (count) => `Convocatoria (${count})`,
  },

  app: {
    lists: "Listas",
    settingsLabel: "Ajustes",
    general: "General",
    languageLabel: "Idioma",
    currencyLabel: "Moneda",
    theme: "Tema",
    privacy: "Privacidad",
    about: "Acerca de",
    done: "Listo",
    zoomLabel: "Zoom",
    usageLabel: "Compartir uso y grabaciones de esta ventana",
    scoutCardLabel: "Ficha de ojeo en el juego",
    appearance: "Apariencia",
    themes: { system: "Sistema", light: "Claro", dark: "Oscuro" },
    tour: {
      label: "Introducción",
      skip: "Omitir",
      back: "Atrás",
      next: "Siguiente",
      done: "Listo",
      progress: (step: number, total: number) => `${step} de ${total}`,
      steps: {
        brand: {
          title: "FM Lens",
          body: "Mira y cambia todo lo de tu partida. Pruébalo antes en una copia.",
        },
        tabs: {
          title: "Secciones",
          body: "Jugadores, personal y clubes. Países, estadios y más en Listas.",
        },
        search: {
          title: "Búsqueda y filtros",
          body: "Escribe un nombre o ID.",
        },
        settings: {
          title: "Ajustes",
          body: "Idioma, moneda, modo claro u oscuro y zoom.",
        },
        status: {
          title: "Conexión",
          body: "Muestra si estás conectado a FM.",
        },
      },
      exercise: {
        list: { title: "Prueba una edición", body: "Abre a cualquiera de la lista." },
        edit: { title: "Editar", body: "Pulsa Editar o haz clic en un valor." },
        profile: { title: "Cambia un valor", body: "Escribe un valor nuevo." },
        apply: { title: "Aplicar", body: "Aplicar envía el cambio a FM. Descartar lo elimina." },
        changes: { title: "Cambios", body: "Cada cambio aplicado, listo para deshacer." },
      },
    },

    noteEditable: "Edición activada",
    noteReadOnly: "Solo lectura",
    noteUnknownBuild: "Solo lectura: esta versión de FM aún no es compatible",
    noteReloadRequired: "FM ha movido sus datos. Pulsa Recargar datos para editar.",

    notConnected: "Sin conexión",
    connected: "Conectado",
    reportProblem: "Informar de un problema",
    wishlist: "Lista de deseos",
    more: "Más",
    debugTag: "DEBUG",
    previewTag: "Vista previa en el navegador, datos de ejemplo",
    noDate: "Sin fecha del juego",
    noDateTitle: "No se pudo leer la fecha del juego, así que no hay edades.",
    reload: "Recargar datos",
    detecting: "Buscando Football Manager…",
    connecting: "Cargando partida…",
    reloading: "Cargando partida…",

    refrozen: {
      title: "Congelado de nuevo desde la última vez",
      waitingTitle: "Lo congelado espera por ahora",
      players: (names) => `Atributos: ${names}`,
      clubs: (names) => `Dinero: ${names}`,
      protected: (names) => `Plantillas protegidas: ${names}`,
      more: (count) => `y ${format(count)} más`,
      waiting: (count) =>
        `${count === 1 ? "1 sigue recordado" : `${format(count)} siguen recordados`}, pero no se congelan ahora: ` +
        "FM Lens aún no puede escribir en esta versión del juego.",
      dismiss: "Cerrar",
    },

    email: {
      title: "Introduce tu correo para usar FM Lens",
      intro: "FM Lens te escribe cuando hay novedades.",
      button: "Continuar",
      sending: "Comprobando…",
      refused: "No ha funcionado. Revisa la dirección e inténtalo de nuevo.",
      failed: "No ha funcionado. Revisa tu conexión e inténtalo de nuevo.",
    },

    connect: {
      title: "Conectar con Football Manager 27",
      intro: "Carga una partida en FM y conecta.",
      notRunning: "Football Manager 27 no se está ejecutando.",
      openFailed: (error) => `No se pudo abrir FM: ${error}`,
      stillLoading: "FM aún se está iniciando. Espera al menú principal.",
      several: "Hay más de una copia de FM abierta. Se usa la primera.",
      button: "Conectar",

      bridge: {
        title: "Configuración inicial",
        intro: "Guarda y cierra FM, y luego Steam.",
        library: "Ayudante",
        installed: "Instalado",
        missing: "No instalado",
        launchOption: "Opción de lanzamiento de Steam",
        set: "Configurada",
        notSet: "Sin configurar",
        steamRunning: "Steam está abierto. Ciérralo antes, o añade tú la opción de lanzamiento.",
        setUp: "Configurar",
        remove: "Quitar el ayudante",
        manual:
          "O, en Steam, haz clic derecho en Football Manager 27 › Propiedades › General › Opciones de lanzamiento, " +
          "e introduce:",
        copy: "Copiar",
        copied: "Copiado",
      },
    },
  },

  compatibility: {
    unknownBuild: (game) => `FM Lens aún no se ha probado con ${game}`,
    unknownBuildText: "Los valores pueden estar mal, así que la edición está desactivada.",
    emailPromise: "Te avisaremos por correo cuando funcione.",
    allowedText:
      "La edición está activada donde pasaron las comprobaciones. Haz una copia de tu partida.",
    failedTitle: "Algunos datos parecen incorrectos",
    reloadHint: "Si una partida aún se estaba cargando, pulsa Recargar datos.",
    noDate: "No se pudo leer la fecha del juego, así que no se muestran las edades.",
    failed: (names) => `Quedan en solo lectura: ${names}.`,
    join: (names) =>
      names.length <= 1 ? names.join("") : `${names.slice(0, -1).join(", ")} y ${names[names.length - 1]}`,
    allow: "Editar de todos modos",
    allowTitle: "Haz antes una copia de tu partida.",
  },

  checks: {
    gameDate: "la fecha del juego",
    players: "los datos de los jugadores",
    positions: "las posiciones",
    attributes: "los atributos",
    personality: "la personalidad",
    liveValues: "la energía, el ritmo de competición, el cansancio y la moral",
    contracts: "los contratos",
    teams: "los equipos",
    staff: "el personal",
    clubs: "los clubes",
    nations: "los países",
    officials: "los árbitros",
    awards: "los premios",
    competitions: "las competiciones",
  },

  update: {
    relaunch: "Reiniciar para actualizar",
    available: (version) => `FM Lens ${version} ya está disponible`,
    download: "Descargar",
    installFailed: (reason) => `No se ha podido actualizar: ${reason}. Descárgala desde su página.`,
    later: "Más tarde",
    checkForUpdates: "Buscar actualizaciones…",
    check: "Buscar actualizaciones",
    checking: "Buscando actualizaciones…",
    upToDate: "FM Lens está actualizado.",
    checkFailed: "No se han podido buscar actualizaciones.",
    whatsNew: (version) => `Novedades de FM Lens ${version}`,
    releaseNotes: "Notas de la versión",
    dismiss: "Cerrar",
    changes: {
      "1.3.5": [
        "La aplicación que descargas ya supera la comprobación más estricta de su firma.",
      ],
      "1.3.4": [
        "Las ediciones masivas de miles de jugadores terminan mucho antes, y Deshacer también.",
        "Edita y deshaz sin esperar mientras Cambios comprueba su registro.",
        "Tu primera edición al abrir FM Lens se aplica al momento.",
        "Adjuntar un archivo o importar una plantilla ya no cierra FM Lens cuando hay una actualización pendiente.",
        "FM Lens comprueba más cosas antes de escribir en tu partida.",
      ],
      "1.3.3": [
        "Deshaz una cesión y el jugador recupera su dorsal, salvo que ahora lo tenga un compañero.",
        "FM Lens ya no se queda bloqueado cuando FM deja de responder.",
        "Las grabaciones de esta ventana muestran ahora como asteriscos los nombres, los clubes y las rutas de archivos de tu partida.",
        "Un paquete de gráficos solo puede mostrar imágenes de su propia carpeta.",
        "Cierra Ajustes mientras FM Lens está ocupado y vuelves al botón de Ajustes.",
      ],
      "1.3.2": [
        "Rechazar una oferta de traspaso ya no cierra FM. Reinicia FM una vez después de esta actualización.",
        "Vuelven los permisos de trabajo, las cesiones, los traspasos, las lesiones y los fichajes de agentes libres si faltaban en tu copia.",
        "Se muestran todas las ofertas por un jugador, también las que tienen plazos, con Retirar y Rechazar en cada una que puedas cerrar.",
        "FM Lens guarda un registro de cada cambio y de cada acción deshecha. Guarda una copia con Exportar registro completo en Cambios.",
        "Las listas se cargan a la vez al conectar y las secciones se abren sin pantalla de carga.",
        "Elige cuántos cambios permite una copa.",
      ],
      "1.3.1": [
        "Un nuevo aspecto: una barra lateral para las secciones, tarjetas limpias y un verde vivo para lo que importa en cada pantalla.",
        "Un anillo junto a cada jugador y miembro del cuerpo técnico muestra la capacidad actual y el potencial de un vistazo.",
        "Tema oscuro redibujado, nuevas tipografías y un nuevo icono de la app.",
        "Versión de mantenimiento: FM Lens se compila con herramientas actualizadas y nada más cambia en su funcionamiento.",
      ],
      "1.3.0": [
        "Un nuevo aspecto: una barra lateral para las secciones, tarjetas limpias y un verde vivo para lo que importa en cada pantalla.",
        "Un anillo junto a cada jugador y miembro del cuerpo técnico muestra la capacidad actual y el potencial de un vistazo.",
        "Tema oscuro redibujado, nuevas tipografías y un nuevo icono de la app.",
      ],
      "1.2.9": [
        "Traspasa a un miembro del cuerpo técnico y elige su nuevo puesto en el mismo paso.",
        "Cinco puestos más: Analista de rendimiento jefe, Médico jefe, Médico, Gestor de cesiones y Director técnico.",
        "Tu club aparece primero en la lista de clubes al fichar o mover a alguien.",
      ],
      "1.2.8": [
        "La plantilla de un club ya no aparece vacía cuando FM mueve a sus jugadores. FM Lens vuelve a leer la partida por sí solo.",
      ],
      "1.2.7": [
        "Físico al mínimo en la pestaña Plantilla: todo el equipo sin energía ni ritmo de competición y con la fatiga al máximo.",
        "Felicidad al mínimo en la pestaña Plantilla: la moral y la felicidad de todos al mínimo.",
      ],
      "1.2.6": [
        "Cada «al máximo» de la pestaña Plantilla tiene ya su «al mínimo»: moral, táctica, cohesión y atributos.",
        "Edita las cuotas mensuales de una cesión, sus condiciones y su traspaso futuro.",
        "Consulta las ofertas y los clubes interesados en un jugador, retira o rechaza una oferta, y añade o quita interés.",
        "Fija cuándo vence una cláusula de rescisión, añade más tipos de cláusula y edita las primas del contrato.",
        "Edita el prestigio y los requisitos de un premio, y los cambios, el videoarbitraje y la tecnología de línea de gol de una competición.",
      ],
      "1.2.5": [
        "El campo Instalaciones corporativas de un club muestra y edita ya el valor correcto.",
        "FM Lens reconoce ya FM27 27.2.1 de Game Pass.",
      ],
      "1.2.4": [
        "Traslada tu club al estadio de otro club, con Deshacer.",
        "Añade, edita y quita afiliaciones entre clubes.",
        "La visión del club, los objetivos de la directiva, las deudas y los patrocinios se editan ya en cualquier equipo donde funcione FM Lens.",
      ],
      "1.2.3": [
        "FM Lens ya funciona con FM27 27.2.1 en Mac y Windows.",
        "Edita la visión del club, los objetivos de la directiva, las deudas y los patrocinios.",
        "Los filtros de jugadores están agrupados y el texto y los espacios son más claros en toda la aplicación.",
      ],
      "1.2.2": [
        "Elige Liga en Jugadores → Filtros para buscar jugadores por la división de su club.",
        "Combina la liga con la posición, la edad o el sueldo y guarda la búsqueda para más adelante.",
      ],
      "1.2.1": [
        "Encuentra todas las acciones de un jugador o miembro del cuerpo técnico en un solo menú Acciones.",
        "Curar, Levantar sanciones y Quitar descontento solo se activan cuando hay algo que arreglar.",
        "Edita sin las líneas de Mín y Máx: una casilla muestra su rango solo cuando un valor se sale de él.",
      ],
      "1.2.0": [
        "Vuelve a editar tu partida en Football Manager 27.2.0.",
        "Edita también los campos en Game Pass 0.9.2667.0 y Epic 27.1.0.",
        "Elige qué comparte FM Lens en la primera pantalla, antes de que se envíe nada.",
      ],
      "1.1.11": [
        "La HA sugerida se acerca más a la del juego y cuenta cada posición que puede ocupar el jugador.",
        "Mira cuándo tus atributos valen más de HA 200.",
        "La HP nunca se cambia por ti, y un aviso indica cuándo la HA supera la HP.",
        "Fijar todos los atributos, las plantillas y la edición en masa mantienen correcta la sugerencia de cada jugador.",
      ],
      "1.1.10": [
        "La HA sugerida ya no sale demasiado alta en un jugador que ya habías editado.",
        "FM Lens recuerda a cada jugador que editas, así que la sugerencia sigue siendo correcta al volver a abrirlo.",
      ],
      "1.1.9": [
        "Ficha personal sin club para cualquier club.",
        "Traspasa personal a un club con la plantilla técnica completa.",
        "Traspasa o nombra un director deportivo.",
        "Evita que el personal se retire.",
        "Edita FM27 de Game Pass, versión 0.9.2562.0.",
      ],
      "1.1.8": [
        "Los candidatos juveniles aparecen solos, sin pulsar Recargar datos.",
        "Los jugadores y el personal nuevos aparecen cuando FM los añade.",
      ],
      "1.1.7": [
        "Edita FM27 27.1.1 de Steam.",
        "Proteger la plantilla: sin lesiones, sanciones ni descontento mientras esté conectado.",
        "Curar también recupera la forma física.",
        "Cambia el nombre del estadio, los colores de las equipaciones y los rivales.",
        "Edita la propiedad, los abonos de temporada y los lazos familiares.",
      ],
      "1.1.6": [
        "Edita el precio medio de la entrada de un club.",
        "Edita FM27 de Game Pass, versión 0.9.2524.0.",
        "Tras una actualización de FM, FM Lens busca su arreglo cada 30 minutos.",
        "Las novedades vuelven a mostrarse tras actualizar.",
      ],
      "1.1.5": [
        "Edita el precio medio de la entrada de un club.",
      ],
      "1.1.4": [
        "Edita FM27 de Game Pass, versión 0.9.2524.0.",
        "Tras una actualización de FM, FM Lens busca su arreglo cada 30 minutos.",
      ],
      "1.1.3": [
        "Edita FM27 27.1.0 de Steam, en Mac y Windows.",
      ],
      "1.1.2": [
        "Las fichas de ojeo se muestran con FM a pantalla completa en macOS.",
        "Traspasa, intercambia o libera a un jugador de tu club en todas las versiones de FM27 que puedes editar.",
      ],
      "1.1.1": [
        "Vuelve a editar FM27 de Game Pass, en su versión completa 0.9.2435.0.",
        "FM27 de Epic Games Store en Windows se abre en solo lectura.",
      ],
      "1.1.0": [
        "Deja el puntero sobre el nombre de un jugador, un miembro del personal o un club en FM para ver la ficha de FM Lens. Haz clic en ella para abrirlo.",
        "Renombra un club: el nombre nuevo se mantiene al reiniciar FM. Usar nombres originales devuelve el anterior.",
        "Acepta el puesto de una selección además del de tu club (Windows).",
        "Deshaz Cancelar traspaso en un fichaje que acordó FM Lens.",
        "Los candidatos juveniles aparecen en la sub-18.",
      ],
      "1.0.0": [
        "Una pestaña Ojeo para cada jugador: mejores roles, probabilidad de desarrollo y Buscar parecidos.",
        "Mejores jugadores y Mejor para ordenan jugadores y personal. Una ficha de ojeo aparece sobre FM: haz clic en ella para abrir al jugador.",
        "Columnas, filtros guardados en todas las listas y filas marcadas para la Edición masiva.",
        "Los cambios de posición ahora se mantienen.",
        "Quitar el descontento ahora pone al máximo la moral, la felicidad y la felicidad con los minutos, y quita al mánager de las personas que no le gustan al jugador. Un solo Deshacer lo revierte todo.",
        "Editar la moral, la felicidad o la felicidad con los minutos ahora cambia solo ese valor.",
        "Añade afinidades e idiomas, edita plazos y recompras, intercambia puestos de la directiva.",
        "FM Lens ahora graba cómo se usa su ventana, para ver qué resulta difícil. Lo que escribes y el nombre de tu mánager quedan ocultos. Desactívalo en Ajustes.",
      ],
      "0.7.10": [
        "Sube los atributos de un jugador y su HA sube con ellos: los cambios se quedan.",
        "Da las gracias: Apoyar FM Lens abre Ko-fi dentro de la app.",
      ],
      "0.7.9": [
        "Congelar mantiene también la habilidad actual: un jugador congelado deja de decaer.",
        "Al editar un jugador, FM Lens sugiere la HA que valen sus atributos.",
        "Pasa el puntero por un atributo para ver qué significa.",
        "Las características llevan los nombres de FM27 y van en sus grupos.",
      ],
      "0.7.8": [
        "Funciona con la actualización de FM27 del 12 de noviembre en Steam.",
        "Ordena cualquier lista y filtra jugadores por salario, valor, altura y personalidad.",
        "Edita la fecha de nacimiento de los empleados y todos los atributos de un jugador.",
      ],
      "0.7.7": [
        "Quitar descontento dura: los motivos no vuelven al pulsar Continuar.",
        "Un cambio de felicidad se mantiene: la moral se ajusta con él.",
        "La edición masiva puede congelar o descongelar toda la lista.",
      ],
      "0.7.6": [
        "La pestaña Personal muestra el personal de cada equipo: primer equipo, sub-21, sub-18.",
      ],
      "0.7.5": [
        "Los perfiles de club tienen una pestaña Personal: todo el personal, por puesto, con HA y HP.",
        "Pide una función desde la Lista de deseos, al pie de la ventana.",
      ],
      "0.7.4": [
        "Comparte una tarjeta de cualquier jugador desde su perfil: una Publicación o una Historia, para copiar o guardar.",
        "La pestaña Contrato muestra el valor base de traspaso del jugador.",
        "Las partidas largas siguen editables: los jugadores nacidos después de 2020 ya no bloquean jugadores ni personal.",
        "Pon una fecha de nacimiento hasta la fecha del juego.",
        "Informar de un problema envía las comprobaciones que no pasaron.",
        "FM Lens pide tu correo una vez en cada ordenador.",
      ],
      "0.7.3": ["Funciona con FM27 27.0.1, el primer parche del juego: vuelven todas las ediciones y acciones."],
      "0.7.2": ["En Windows, Traspasar, Intercambiar y Ceder ya no fallan con un error de LoadLibraryW."],
      "0.7.1": [
        "Los fichajes jóvenes se unen a tu primer equipo, no al sub-21.",
        "Escribe las fechas con dígitos o elígelas en un calendario nuevo que sigue la fecha del juego.",
        "Permiso de trabajo indica No necesario cuando FM no daría ninguno.",
        "Atributos al máximo sube la HA y la HP a 200.",
        "Cambios nombra las acciones de plantilla, como Levantar sanciones.",
        "En un perfil, Editar pasa a Hecho mientras editas.",
      ],
      "0.7.0": [
        "Traspasar, Intercambiar y Rescindir pasan por el propio FM: traspasos reales, con su cantidad y su historial.",
        "Los Mac con Intel tienen todas las acciones que se ejecutan dentro de FM.",
        "En Windows, consulta y cierra las promesas de un jugador en la pestaña Moral.",
        "Los nombres de FM para promesas, formaciones y motivos de descontento, nunca números.",
        "Consulta todos los resultados de búsqueda y filtra todas las listas.",
        "Lo que congelas se mantiene durante las vacaciones largas.",
      ],
      "0.6.2": [
        "FM Lens ya está en Windows. Descárgalo en getfmlens.com.",
        "En Windows, las actualizaciones se descargan en segundo plano y se instalan al pulsar Reiniciar para actualizar.",
        "En Windows, Buscar actualizaciones está en Ajustes, Acerca de.",
        "Solo se ejecuta un FM Lens a la vez: al abrirlo de nuevo, su ventana pasa al frente.",
      ],
      "0.6.1": [
        "Un perfil del jugador nuevo: pestañas Atributos, Moral, Contrato, Médico y Trayectoria, e indicadores de estado bajo el nombre que las abren.",
        "Ajustes se abre en su propia ventana desde el engranaje o con Cmd+,.",
        "Todas las listas tienen Filtros, con una etiqueta que puedes quitar para cada filtro activo.",
        "Los nombres de FM para los puestos del cuerpo técnico, Candidatos de cantera y Saturado, donde FM Lens mostraba números.",
        "El diálogo de Fichaje te avisa cuando fichar a un jugador cancela un traspaso que ya tiene acordado.",
      ],
      "0.6.0": [
        "Las actualizaciones de FM Lens siguen usando el asistente que ya se ejecuta en FM. Las funciones compatibles siguen funcionando sin reiniciar el juego.",
        "Un asistente antiguo puede no actualizar las pantallas de FM al instante o admitir una acción nueva. Se actualizará la próxima vez que inicies FM.",
        "Las acciones de la plantilla y las herramientas del perfil son más fáciles de encontrar.",
      ],
      "0.5.11": [
        "Afinidades: cambia un club o una persona por otro.",
        "Si FM estaba abierto mientras FM Lens se actualizaba, la edición queda desactivada hasta que reinicies FM desde Steam.",
        "Los archivos de un informe son privados hasta que lo envías, y las exportaciones CSV ya no ejecutan fórmulas.",
        "FM Lens ahora cuenta el uso de forma anónima, sin nombres ni valores de tu partida. Desactívalo en Ajustes.",
      ],
      "0.5.10": [
        "En Mac con Intel, cada Aplicar y Deshacer completado pide a FM que actualice el registro editado y las pantallas abiertas sin pulsar Continuar.",
        "Reinicia FM una vez tras actualizar para cargar el nuevo asistente.",
      ],
      "0.5.9": [
        "Informar de un problema admite capturas y un vídeo: adjúntalos, pégalos o suéltalos.",
        "Deshacer y cerrar una promesa se detienen si FM lo ha cambiado. Una táctica que FM Lens no sabe nombrar se queda como está.",
      ],
      "0.5.8": [
        "En Apple Silicon, cada Aplicar y Deshacer completado pide a FM que actualice el registro editado y las pantallas abiertas sin pulsar Continuar.",
        "Reinicia FM una vez tras actualizar para cargar el nuevo asistente.",
      ],
      "0.5.7": [
        "En Apple Silicon, Aplicar y Deshacer actualizan los atributos y la fecha de fin de contrato en FM sin pulsar Continuar.",
        "Reinicia FM una vez tras actualizar para cargar el nuevo asistente.",
      ],
      "0.5.6": [
        "Informar de un problema se abre en FM Lens, al pie de la ventana. Cuenta qué pasó y pulsa Enviar.",
        "Buscar actualizaciones… está en el menú FM Lens.",
        "Textos más cortos y claros en toda la app, también en los diálogos de traspaso.",
      ],
      "0.5.5": [
        "Traspasa jugadores de tu propio club. FM hace el traspaso y mueve el precio.",
      ],
      "0.5.4": [
        "Cambia la duración de una lesión o quita una sola lesión.",
        "Consulta y cambia las formaciones de un mánager con y sin balón.",
        "Consulta y cambia las valoraciones de estilo de un país.",
        "Consulta las reglas de una competición.",
        "Consulta las promesas hechas a un jugador y cierra una abierta.",
        "Cambiar de club: pasa a ser el mánager de otro club.",
      ],
      "0.5.3": [
        "Los archivos, los ajustes y el ayudante de Steam usan ahora el nombre FM Lens. Tu configuración se ha conservado.",
      ],
      "0.5.2": [
        "Informar de un problema, en Ajustes, abre un informe de error con tus versiones y cambios ya rellenados.",
        "Cuando FM mueve sus datos, FM Lens vuelve a leer la partida solo: ya no hace falta pulsar Recargar datos.",
        "Las actualizaciones se instalan en segundo plano. Pulsa Reiniciar para actualizar, al pie de la ventana, cuando te venga bien.",
      ],
    },
  },

  star: {
    ask: "FM Lens es gratis y de código abierto, y lo seguirá siendo. Una estrella en GitHub me anima.",
    button: "Dar una estrella en GitHub",
    notNow: "Ahora no",
  },

  support: {
    button: "Apoyar FM Lens",
    title: "Da las gracias",
    browser: "Abrir en el navegador",
  },

  edit: {
    appliedTitle: "Aplicado",
    unknownNation: "País desconocido",
    edit: "Editar",
    editTitle: "Editar este perfil",
    startFailed: (reason) => `No se ha podido empezar a editar: ${reason}`,
    positionRating: (position) => `Valoración de ${position}`,
    womenStyle: (style) => `${style} (femenino)`,
    was: (value) => `antes: ${value}`,
    invalid: (min, max) => `Introduce un número entero de ${min} a ${max}`,
    least: (value) => `Mín.: ${value}`,
    most: (value) => `Máx.: ${value}`,
    invalidDate: (from, to) => `Introduce una fecha del ${from} al ${to}`,
    dateParts: { day: "dd", month: "mm", year: "aaaa" },
    pickDate: "Calendario",
    previousMonth: "Mes anterior",
    nextMonth: "Mes siguiente",
    previousYear: "Año anterior",
    nextYear: "Año siguiente",
    wageDisplay: (amount) => `FM puede mostrar aproximadamente ${amount} por semana; se guardará el importe introducido.`,
    invalidMoney: (from, to) => `Introduce un importe entero de ${from} a ${to}`,
    invalidPercentage: (from, to) => `Introduce un porcentaje entero de ${from} a ${to}`,
    invalidDecimal: (from, to) => `Introduce un número con hasta dos decimales de ${from} a ${to}`,
    percent: "%",
    yes: "Sí",
    no: "No",
    substitutions: (allowed: number, named: number, stoppages: number) =>
      stoppages > 0 ? `${allowed} de ${named}, ${stoppages} paradas` : `${allowed} de ${named}`,
    substitutionsUnset: "Por defecto",
    none: "ninguno",

    // El pie
    footer: "Editando",
    changes: changeCount,
    invalidCount: (count) => (count === 1 ? "1 no válido" : `${count} no válidos`),
    review: "Revisar",
    reviewList: "Cambios por aplicar",
    discard: "Descartar",
    apply: "Aplicar",
    applying: "Aplicando…",
    applyBlocked: "Corrige antes los valores no válidos",
    done: "Hecho",
    confirmDiscard: (count) => `¿Descartar ${changes(count)}?`,
    keepEditing: "Seguir editando",

    // Tras aplicar
    applied: (count) =>
      count === 0
        ? "No se ha aplicado ningún cambio"
        : count === 1
          ? "1 cambio aplicado."
          : `${format(count)} cambios aplicados.`,
    nothingToChange: "Nada que cambiar. FM ya tiene estos valores.",
    refused: (label, reason) => `${label}: ${reason}`,
    rereadFailed: (reason) => `No se han podido volver a leer los valores: ${reason}`,
    dismiss: "Cerrar",
  },

  changes: {
    nav: "Cambios",
    title: "Cambios de esta sesión",
    swappedWith: (name) => `Intercambiado por ${name}`,
    shortName: (change) => `Nombre corto ${change}`,
    fee: (amount) => `Traspaso: ${amount}`,
    joins: (date) => `Se incorpora el ${date}`,
    healed: (count) => (count === 1 ? "1 lesión curada" : `${format(count)} lesiones curadas`),
    injuryAdded: "Lesión añadida",
    objectiveAdded: "Añadido",
    objectiveRemoved: "Eliminado",
    objectiveAchieved: "Cumplido",
    objectiveFailed: "No cumplido",
    lifted: (count) => (count === 1 ? "1 sanción levantada" : `${format(count)} sanciones levantadas`),
    promiseClosed: (name) => `Promesa cerrada: ${name}`,
    keptPlaying: (date) => (date === null ? "Seguirá jugando" : `Retirada del ${date} evitada`),
    count: (total, undone) => {
      const count = changeCount(total);
      if (undone === 0) {
        return count;
      }
      return `${count}, ${undone === 1 ? "1 deshecho" : `${format(undone)} deshechos`}`;
    },
    empty: "Aún no hay cambios.",
    columns: {
      time: "Hora",
      name: "Nombre",
      field: "Campo",
      change: "Cambio",
      status: "Estado",
    },
    kinds: { player: "Jugador", staff: "Personal", club: "Club", nation: "País", official: "Árbitro", award: "Premio", competition: "Competición" },
    stored: (change) => `valor interno ${change}`,
    undone: (time) => `Deshecho a las ${time}`,
    earlierGame: "Partida anterior",
    exportLog: "Exportar registro completo",
    logBroken: (entry) => `El registro completo se ha alterado fuera de FM Lens, desde la entrada ${format(entry)}.`,
    logMissing: (count) =>
      count === 1
        ? "1 cambio no se ha podido guardar en el registro completo."
        : `${format(count)} cambios no se han podido guardar en el registro completo.`,
    undo: "Deshacer",
    undoTitle: (label) => `Volver a escribir en el juego el valor anterior de ${label}`,
    undoLaterFirst: (label) => `${label} se volvió a cambiar después. Deshaz primero el cambio posterior.`,
    batch: "Edición masiva",
    batchCount: (total, remaining) =>
      remaining === 0 ? `${changes(total)}, todos deshechos` : `${changes(total)}, ${format(remaining)} sin deshacer`,
    showChanges: "Mostrar cambios",
    hideChanges: "Ocultar cambios",
    undoBatch: "Deshacer edición masiva",
    undoAll: "Deshacer todo",
    undoBatchTitle: (remaining) =>
      "Volver a escribir en el juego los valores anteriores de esta edición masiva " +
      (remaining === 1 ? "(1 aún vigente)" : `(${format(remaining)} aún vigentes)`),

    // Páginas
    pages: "Páginas de la lista",
    batchPages: "Páginas de los cambios de esta edición masiva",
    previous: "Anterior",
    next: "Siguiente",
    range: (first, last, total) => `${format(first)}–${format(last)} de ${format(total)}`,
  },

  export: {
    button: "Exportar",
    buttonTitle: "Exportar a CSV o JSON",
    title: "Exportar jugadores",
    scope: (count) =>
      count === 0
        ? "Ningún jugador coincide con la búsqueda y los filtros."
        : count === 1
          ? "1 jugador"
          : `${format(count)} jugadores`,
    formatLabel: "Formato",
    formats: {
      csv: "CSV, separado por comas",
      csvSemicolon: "CSV, separado por punto y coma",
      json: "JSON",
    },
    contents: "El dinero va en libras.",
    export: "Exportar",
    exporting: "Exportando…",
    done: (count, file) =>
      `${count === 1 ? "1 jugador exportado" : `${format(count)} jugadores exportados`} a ${file}`,
    folder: (folder) => `en ${folder}`,
    skipped: (count) =>
      `${count === 1 ? "1 jugador cambió" : `${format(count)} jugadores cambiaron`} en el juego mientras se ` +
      "leían, y se dejaron fuera.",
    open: "Abrir",
    openTitle: "Abrir el archivo con la aplicación que tu sistema usa para él",
    show: "Mostrar en la carpeta",
    showTitle: "Mostrar el archivo en su carpeta",
    close: "Cerrar",
  },

  share: {
    button: "Compartir",
    buttonTitle: "Compartir una tarjeta de este jugador",
    title: "Compartir tarjeta",
    formatLabel: "Tamaño",
    formats: { post: "Publicación", story: "Historia" },
    showAbility: "Mostrar HA y HP",
    preview: (name: string) => `Tarjeta de ${name}`,
    drawFailed: "No se pudo dibujar la tarjeta.",
    copyImage: "Copiar imagen",
    copied: "Imagen copiada",
    copyFailed: "No se pudo copiar al portapapeles.",
    save: "Guardar PNG",
    saved: (file: string) => `Guardado como ${file}`,
    show: "Mostrar en la carpeta",
    copyCaption: "Copiar texto",
    captionCopied: "Texto copiado",
    close: "Cerrar",
    age: (age: number) => `${age} años`,
    value: "Valor",
    wage: "Salario",
    perWeek: "/sem.",
    footer: "Descubierto con FM Lens · getfmlens.com",
    caption: (young: boolean) =>
      young ? "Mira qué joya he encontrado en mi partida de FM27" : "Mira qué jugador he encontrado en mi partida de FM27",
  },

  massEdit: {
    button: "Edición masiva",
    buttonTitle: "Editar a todos los de la lista",
    buttonTitleSelected: "Editar los que has seleccionado",
    title: {
      player: "Edición masiva de jugadores",
      staff: "Edición masiva de personal",
      club: "Edición masiva de clubes",
    },

    // A qué se aplica
    scope: (entity, total) =>
      total === 1
        ? `El ${nouns[entity].one} que muestra ahora la lista (búsqueda y filtros)`
        : `Los ${entityCount(entity, total)} que muestra ahora la lista (búsqueda y filtros)`,
    scopeSelected: (entity, total) =>
      total === 1
        ? `Solo el ${nouns[entity].one} que has seleccionado`
        : `Solo los ${entityCount(entity, total)} que has seleccionado`,
    scopeNone: (entity) =>
      `Ningún ${nouns[entity].one} coincide con la búsqueda y los filtros, así que no hay nada que cambiar.`,
    scopeTooMany: (entity, total, limit) =>
      `Los ${entityCount(entity, total)} que muestra la lista son más de los que admite una edición masiva ` +
      `(${format(limit)}). Acota antes la búsqueda o los filtros.`,
    scopeTooManySelected: (entity, total, limit) =>
      `Los ${entityCount(entity, total)} que has seleccionado son más de los que admite una edición masiva ` +
      `(${format(limit)}). Desmarca algunos.`,
    loadingFields: "Leyendo los campos…",
    fieldsFailed: (reason) => `No se han podido leer los campos: ${reason}`,
    toFreeze,
    frozenCount: (frozen, count) =>
      `${format(count)} ${frozen ? "congelado" : "descongelado"}${count === 1 ? "" : "s"}`,
    freezeFailed: (count, reason) => `No se han podido congelar ${format(count)}: ${reason}`,

    // Los campos que cambiar
    groups: {
      ability: "Habilidad",
      technical: "Atributos técnicos",
      mental: "Atributos mentales",
      physical: "Atributos físicos",
      goalkeeping: "Atributos de portero",
      hidden: "Atributos ocultos",
      feet: "Pies",
      coaching: "Atributos de entrenamiento",
      knowledge: "Atributos de conocimiento",
      medical: "Atributos médicos",
      positions: "Posiciones",
      personality: "Personalidad",
      reputation: "Reputación",
      international: "Internacional",
      contract: "Contrato",
      facilities: "Instalaciones",
      finances: "Finanzas",
      stadium: "Estadio",
      traits: "Características",
      health: "Médico",
      other: "Otros",
    },
    fieldsLabel: "Campos que cambiar",
    row: (position) => `Cambio ${position}`,
    field: "Campo",
    operation: "Operación",
    operations: { set: "Fijar en", add: "Sumar", scale: "Escalar al %" },
    values: { set: "Valor", add: "Cantidad", scale: "Porcentaje" },
    addTitle: "Un número negativo resta.",
    addPointsTitle: "70 % + 10 = 80 %. Un número negativo resta.",
    rangeHint: (min, max) => `${format(min)}–${format(max)}`,
    amountHint: (max) => `±${format(max)}`,
    ofCurrent: "% del valor actual",
    percentTitle: "100 lo mantiene, 50 lo reduce a la mitad",
    invalidAdd: (min, max) => `Introduce un número entero de ${format(min)} a ${format(max)}`,
    invalidPercent: (min, max) => `Introduce un porcentaje entero de ${min} a ${max}`,
    dateSetOnly: "Una fecha solo se puede fijar",
    addField: "Añadir un campo",
    addFieldFull: (max) => `Una edición masiva cambia hasta ${max} campos`,
    remove: "Quitar este campo",
    removeLast: "Una edición masiva necesita al menos un campo",

    // La vista previa
    preview: "Vista previa",
    previewing: "Generando la vista previa…",
    previewBlocked: "Rellena cada campo con un valor válido para ver la vista previa",
    summary: (entity, preview) =>
      [
        preview.changes === 0
          ? !preview.freeze?.count && "Ningún cambio"
          : `${changes(preview.changes)} en ${format(preview.targets - preview.unchanged)} de ` +
            entityCount(entity, preview.targets),
        preview.unchanged > 0 &&
          (preview.unchanged === 1
            ? "1 ya tiene estos valores"
            : `${format(preview.unchanged)} ya tienen estos valores`),
        preview.skippedCount > 0 && valuesLeftAlone(preview.skippedCount),
        !!preview.freeze?.count && toFreeze(preview.freeze.frozen, preview.freeze.count),
      ]
        .filter(Boolean)
        .join(", "),
    tableLabel: "Cambios que haría la edición masiva",
    columns: { name: "Nombre", field: "Campo", change: "Cambio", reason: "Motivo" },
    more: (count) => `y ${format(count)} más`,
    skippedHeading: valuesLeftAlone,
    skippedLabel: "Valores que la edición masiva deja sin tocar",

    // Aplicar y deshacer
    apply: "Aplicar",
    applying: "Aplicando…",
    applyTitle: (count) => `Escribir ${changes(count)} en el juego`,
    applyFirst: "Genera antes la vista previa de la edición masiva",
    applyNothing: "La vista previa no tiene cambios que escribir",
    applied: (count) =>
      count === 0
        ? "No se ha escrito ningún cambio"
        : count === 1
          ? "1 cambio aplicado"
          : `${format(count)} cambios aplicados`,
    failure: (name, label, reason) => `${name}, ${label}: ${reason}`,
    undo: "Deshacer esta edición masiva",
    undoing: "Deshaciendo…",
    undoTitle: "Volver a escribir en el juego los valores anteriores de esta edición masiva",
    undone: (count) =>
      count === 0
        ? "No se ha deshecho nada"
        : count === 1
          ? "1 cambio deshecho"
          : `${format(count)} cambios deshechos`,
    undoFailure: (who, reason) => `${who}: ${reason}`,
    changeNumber: (id) => `Cambio ${id}`,
    close: "Cerrar",
  },

  comparison: {
    compare: "Comparar",
    add: "Añadir a la comparación",
    remove: "Quitar de la comparación",
    full: (max) => `Una comparación admite hasta ${max} jugadores. Quita uno para añadir a este jugador.`,

    // La bandeja bajo la lista de jugadores
    trayLabel: "Jugadores que comparar",
    removePlayer: (name) => `Quitar de la comparación: ${name}`,
    clear: "Vaciar",
    open: (count) => `Comparar (${count})`,

    // El diálogo
    title: "Comparación",
    tooFew: "Añade al menos dos jugadores para compararlos.",
    loading: "Cargando los jugadores…",
    tableLabel: "Valores de los jugadores comparados",
    highest: "el más alto",
    lowest: "el más bajo",
    profile: "Perfil",
    close: "Cerrar",
  },

  move: {
    button: "Traspasar",
    buttonTitle: "Traspasarlo, intercambiarlo o cederlo",

    // El diálogo
    title: "Traspaso",
    from: "Origen",
    to: "Destino",

    modeLabel: "Tipo de movimiento",
    modeMove: "Traspasar a un club",
    modeSwap: "Intercambiar por un jugador",
    modeLoan: "Ceder a un club",

    // El club
    searchLabel: "Buscar el club al que traspasar",
    resultsLabel: "Clubes encontrados",
    searching: "Buscando clubes…",
    searchFailed: (reason) => `No se han podido buscar los clubes: ${reason}`,
    more: (count) => `y ${format(count)} más`,
    change: "Elegir otro club",

    // El precio
    feeHeading: "Precio",
    fee: "Precio del traspaso",
    feeInvalid: (max) => `Introduce un importe entero, de 0 a ${max}`,
    pays: (club, fee, balance, budget) =>
      `${club} paga ${fee}: saldo ${balance}${budget === null ? "" : `, presupuesto de fichajes ${budget}`}`,
    receives: (club, fee, balance) => `${club} recibe ${fee}: saldo ${balance}`,
    gameFee: (buyer, seller, fee) => `${buyer} paga ${fee} a ${seller}`,
    noFinances: (club) => `${club} no tiene finanzas en FM, así que su dinero no cambia`,

    // El contrato
    wageInvalid: "Introduce un importe entero, 0 o más",
    expiresInvalid: "Introduce una fecha",

    // El traspaso
    chooseClub: "Elige el club al que traspasar al jugador.",
    fixTerms: "Corrige antes el precio o los valores del contrato.",
    checking: "Comprobando el traspaso…",
    route: (from, to) => `${from} → ${to}`,
    permanent: "No se puede deshacer.",

    // El intercambio
    swapTitle: "Intercambiar por un jugador",
    swapWith: "Intercambiar por",
    playerSearchLabel: "Buscar el jugador por el que intercambiar",
    playerSearch: "Buscar jugadores de este club por nombre",
    playersLabel: "Jugadores encontrados",
    playersSearching: "Buscando jugadores…",
    playersSearchFailed: (reason) => `No se han podido buscar los jugadores: ${reason}`,
    playersEmpty: (query) =>
      query === "" ? "Este club no tiene jugadores." : `Ningún jugador de este club coincide con «${query}».`,
    changePlayer: "Elegir otro jugador",

    swapContract: "Cada uno conserva su contrato.",
    // Mover a un miembro del personal
    staffButtonTitle: "Moverlo a otro club",
    staffChooseClub: "Elige el club al que mover a este miembro del personal.",
    staffContract: "Mismo puesto y contrato.",
    staffHireContract: "FM fija el sueldo y las fechas.",
    staffReleased: (name) => `${name} queda libre.`,
    managerButton: "Cambiar de club",
    managerButtonTitle: "Pasar a ser el mánager de otro club",
    managerTitle: "Cambiar de club",
    managerContract: "El juego te hace un contrato de mánager en sus propios términos.",
    managerDisplaced: (name) => `${name} pierde su puesto`,
    managerMove: "Cambiar de club",
    managerMoving: "Cambiando de club…",
    nationalButton: "Selección",
    nationalButtonTitle: "Dirigir una selección",
    nationalTitle: "Dirigir una selección",
    nationalChoose: "Elige una selección.",
    nationalMove: "Aceptar el puesto",
    nationalMoving: "Aceptando el puesto…",
    nationalSearchLabel: "Buscar la selección que dirigir",
    nationalResultsLabel: "Selecciones encontradas",
    nationalChange: "Elegir otra selección",
    nationalChecking: "Comprobando…",
    nationalLeaves: (team) => `Dejas ${team}`,
    swapChooseClub: "Elige el club del jugador por el que intercambiar.",
    swapChoosePlayer: "Elige el jugador por el que intercambiar.",
    swapChecking: "Comprobando el intercambio…",
    swapRoute: (player, from, to, other) => `${player}: ${from} → ${to}\n${other}: ${to} → ${from}`,

    // Intercambiar el puesto de un directivo
    boardButton: "Intercambiar puesto",
    boardButtonTitle: "Intercambiar el puesto con otro directivo",
    boardTitle: "Intercambiar puesto",
    boardChooseClub: "Elige el club del otro directivo.",
    boardChooseMember: "Elige el directivo por el que intercambiar.",
    boardMembersLabel: "Directiva",
    boardReading: "Leyendo la directiva…",
    boardFailed: (reason) => `No se pudo leer la directiva: ${reason}`,
    boardEmpty: "No hay nadie más en esta directiva.",
    changeMember: "Elegir otro directivo",
    boardContract: "Cada uno recibe el puesto y el sueldo del otro.",
    boardRoute: (player, job, to, other, otherJob, from) =>
      `${player} → ${to} (${job})\n${other} → ${from} (${otherJob})`,

    // El pie
    move: "Traspasar",
    moving: "Traspasando…",
    cancel: "Cancelar",
    swap: "Intercambiar",
    swapping: "Intercambiando…",
    loanTitle: "Cesión",
    loanChooseClub: "Elige el club al que cederlo.",
    loanEndsAfterToday: "Elige una fecha posterior a hoy",
    joinsFromToday: "Elige hoy o una fecha posterior",
    loan: "Ceder",
    loaning: "Cediendo…",
    signButton: "Fichar",
    signButtonTitle: "Ficharlo por un club",
    signTitle: "Fichaje",
    signChooseClub: "Elige el club que lo ficha.",
    sign: "Fichar",
    signing: "Fichando…",
    replacesMove: (club, date) => `Reemplaza su fichaje por ${club} del ${date}`,
  },

  ties: {
    heading: "Nacionalidad y formación local",
    nationalities: "Nacionalidades secundarias",
    trainedInNation: "Formado en el país",
    trainedAtClub: "Formado en el club",
    none: "Ninguna",
    rules: {
      1: "Formado localmente 15-21",
      2: "Formado localmente 0-21",
      5: "Formado localmente 15-21 (sin cesiones)",
      10: "Formado localmente 0-19 (1 año)",
    },
    rule: (code) => `Regla de formación local ${format(code)}`,

    // El botón y su diálogo
    change: "Cambiar",
    changeTitle: "Cambiar sus otras nacionalidades y su formación local",
    title: "Nacionalidad y formación local",
    hint: "Los cambios llegan a FM al momento.",
    full: "Su lista está llena, así que no se puede añadir nada.",
    nationOf: (name) => `País en lugar de ${name}`,
    ruleOf: (name) => `Regla de formación local para ${name}`,
    remove: "Quitar",
    removeTitle: (name) => `Quitar ${name}`,
    addNationality: "Añadir una nacionalidad…",
    addNation: "Añadir un país…",
    newRule: "Regla de formación local del nuevo país",
    add: "Añadir",
    working: "Escribiendo en el juego…",
    close: "Cerrar",
  },

  lists: {
    likesTitle: "Cambiar las personas y los clubes que le gustan y disgustan",
    rivalsTitle: "Cambiar los rivales de este club",
    strengthOf: (name) => `Intensidad para ${name}`,
    languagesTitle: "Cambiar cómo de bien habla cada idioma",
    levelOf: (name) => `Nivel de ${name}`,
    raisedBack: "FM lo vuelve a subir por su cuenta",
    injuriesTitle: "Cambiar cuántos días dura cada lesión",
    daysOut: "Días de baja",
    daysOf: (name) => `Días de baja por ${name}`,
    save: "Guardar",
    addTo: (list) => `Añadir a ${list.toLowerCase()}`,
    replace: "Sustituir",
    replaceTitle: (name) => `Sustituir ${name}`,
    insteadOf: (name) => `En lugar de ${name}`,
    searchClubs: "Buscar clubes",
    searchPeople: "Buscar jugadores y empleados",
    searchLanguages: "Buscar idiomas",
    searching: "Buscando…",
    searchFailed: (reason) => `No se pudo buscar: ${reason}`,
    noMatch: (query) => (query === "" ? "No se encontró nada." : `Nada coincide con «${query}».`),
    back: "Atrás",
  },

  clauses: {
    change: "Cambiar",
    changeTitle: "Cambiar sus primas y cláusulas",
    title: "Primas y cláusulas",
    hint: "Los cambios llegan a FM al momento.",
    full: "Este contrato no tiene sitio para otra cláusula.",
    amountOf: (name) => `Importe de ${name}`,
    conditionOf: (name) => `Condición de ${name}`,
    targetOf: (name) => `Competición a la que clasifica ${name}`,
    save: "Guardar",
    remove: "Quitar",
    removeTitle: (name) => `Quitar ${name}`,
    addKind: "Cláusula que añadir",
    newAmount: "Importe de la nueva cláusula",
    expiryOf: (name) => `Fecha de vencimiento de ${name}`,
    add: "Añadir",
    outOfRange: (max, min = 0) => `Escribe un número entero de ${min} a ${max}.`,
    working: "Escribiendo en el juego…",
    close: "Cerrar",
  },

  templates: {
    button: "Clonar y plantillas",
    title: "Clonar y plantillas",
    groups: {
      ability: "CA / PA",
      attributes: "Atributos (también los ocultos)",
      personality: "Personalidad",
      positions: "Posiciones",
      traits: "Características",
    },
    copyHeading: "Copiar de un jugador",
    findPlayer: "Buscar jugador",
    found: "Jugadores encontrados",
    freeAgent: "Libre",
    capture: (name) => (name ? `Copiar a ${name}` : "Copiar jugador"),
    libraryHeading: "Plantillas guardadas",
    library: "Plantilla",
    choose: "Elige una plantilla",
    noneSaved: "No hay plantillas guardadas",
    name: "Nombre",
    save: "Guardar",
    remove: "Eliminar",
    fieldCount: (count) => (count === 1 ? "1 campo" : `${format(count)} campos`),
    jsonHeading: "Importar o exportar JSON",
    json: "JSON de la plantilla",
    loadJson: "Cargar JSON",
    showJson: "Ver JSON",
    importFile: "Importar archivo",
    applyHeading: (total, query) =>
      `Aplicar a ${total === 1 ? "1 jugador" : `${format(total)} jugadores`}${query ? ` que coinciden con «${query}»` : ""}`,
    applyHeadingSelected: (total) =>
      total === 1
        ? "Aplicar al jugador que has seleccionado"
        : `Aplicar a los ${format(total)} jugadores que has seleccionado`,
    limit: "Solo estos ID de jugador",
    limitPlaceholder: "Todos",
    preview: "Vista previa",
    previewLabel: "Vista previa de la plantilla",
    summary: (targets, changes, skipped, unchanged) =>
      `${targets === 1 ? "1 jugador" : `${format(targets)} jugadores`}, ${changeCount(changes)}, ` +
      `${format(skipped)} omitidos, ${format(unchanged)} ya puestos`,
    tableLabel: "Cambios que se aplicarán",
    columns: { player: "Jugador", uid: "ID", field: "Campo", change: "Cambio" },
    firstRows: (count) => `Se muestran los primeros ${format(count)} cambios.`,
    skipped: "Omitidos",
    apply: (count) => (count === 0 ? "Aplicar" : `Aplicar ${changes(count)}`),
    applied: (count) => (count === 0 ? "No ha cambiado nada." : `${changes(count)} aplicados.`),
    undo: "Deshacer",
    undone: (count) => (count === 0 ? "No se ha deshecho nada." : `${changes(count)} deshechos.`),
    working: "Trabajando…",
    close: "Cerrar",
    savedNotice: "Plantilla guardada.",
    loadedNotice: "Plantilla cargada. Guárdala para conservarla.",
    removedNotice: "Plantilla eliminada.",
    nameTaken: "Ya hay una plantilla con ese nombre. Elige otro.",
    libraryFull: (max) => `Puedes guardar hasta ${max} plantillas. Elimina una antes.`,
    tooBig: "Los archivos de plantilla deben ocupar menos de 128 KB.",
    invalid: "No es una plantilla de jugador de FM Lens.",
    badIds: "Escribe los ID de jugador separados por comas o espacios.",
  },

  report: {
    title: "Informar de un problema",
    what: "¿Qué pasó?",
    sentWith: "Se publica, con tus versiones y tus cambios recientes.",
    attach: "Adjuntar",
    files: "Archivos",
    video: "Vídeo",
    remove: (name: string) => `Quitar ${name}`,
    fileProblem: {
      type: "Solo imágenes y vídeos MP4 o MOV.",
      count: "Hasta 5 imágenes y 1 vídeo.",
      size: "Imágenes de hasta 10\u00a0MB, vídeos de hasta 50\u00a0MB.",
    },
    send: "Enviar",
    sending: "Enviando…",
    cancel: "Cancelar",
    sent: "Enviado. Gracias.",
    close: "Cerrar",
    tooMany: "Demasiados informes desde aquí. Vuelve a intentarlo en una hora.",
    failed: "No se pudo enviar. Inténtalo más tarde.",
  },
  wish: {
    title: "Lista de deseos",
    what: "¿Qué debería hacer FM Lens a continuación?",
    sentWith: "Se publica, con tu versión de FM Lens, la de FM y tu sistema.",
    tooMany: "Demasiados desde aquí. Vuelve a intentarlo en una hora.",
  },

  rename: {
    button: "Renombrar",
    title: "Renombrar club",
    name: "Nombre",
    shortName: "Nombre corto",
    rename: "Renombrar",
    renaming: "Renombrando…",
    cancel: "Cancelar",
    appManagement: "Abrir Gestión de apps",
    original: "Usar nombres originales",
  },

  release: {
    button: "Rescindir",
    buttonTitle: "Rescindir su contrato. Pasa a ser agente libre.",

    // El diálogo
    title: "Rescisión",
    from: "Sale de",
    checking: "Comprobando la rescisión…",
    ready: (club) => `${club} → agente libre`,

    // El pie
    release: "Rescindir",
    releasing: "Rescindiendo…",
    cancel: "Cancelar",
  },

  endLoan: {
    button: "Terminar cesión",
    buttonTitle: "Vuelve a su club.",

    // El diálogo
    title: "Terminar cesión",
    from: "Cedido en",
    checking: "Comprobando la cesión…",
    ready: (from, to) => `${from} → ${to}`,
    feeDropped: (fee) => `Se pierde el traspaso futuro de ${fee}.`,

    // El pie
    end: "Terminar cesión",
    ending: "Terminando…",
    cancel: "Cancelar",
  },

  cancelTransfer: {
    button: "Cancelar traspaso",
    buttonTitle: "Cancela el traspaso que FM acordó para más adelante.",

    // El diálogo
    title: "Cancelar traspaso",
    from: "Se incorpora a",
    checking: "Comprobando el traspaso…",
    ready: (dates) => `Previsto para ${dates}`,
    permanent: "No se puede deshacer.",

    // El pie
    confirm: "Cancelar traspaso",
    cancelling: "Cancelando…",
    cancel: "Mantenerlo",
  },

  withdrawOffers: {
    button: "Retirar ofertas",
    buttonTitle: "Haz que FM retire todas las ofertas por este jugador.",

    // El diálogo
    title: "Retirar ofertas",
    from: "Ofertas",
    checking: "Comprobando las ofertas…",
    permanent: "No se puede deshacer.",

    // El pie
    confirm: "Retirar ofertas",
    withdrawing: "Retirando…",
    cancel: "Mantenerlas",
  },

  squad: {
    teamsLabel: "Equipo",
    teams: {
      first: "Primer equipo",
      b: "Equipo B",
      age: (limit) => `Sub-${limit}`,
      youth: "Candidatos de cantera",
      other: (place) => `Equipo ${place}`,
    },
    noTeams: "Este club no tiene equipos.",
    loading: "Leyendo la plantilla…",
    empty: "No hay jugadores en este equipo.",

    // Sobre la tabla
    players: (count) => entityCount("player", count),
    averageAge: (age) => `edad media ${age}`,
    captains: (captain, viceCaptain) => `Capitán: ${captain}, vicecapitán: ${viceCaptain}`,

    // Las acciones sobre todo el equipo
    actionsLabel: "Acciones sobre todo el equipo",
    healAll: "Curar",
    injuredCount: (injured) => (injured === 1 ? "1 lesionado" : `${format(injured)} lesionados`),
    healAllTitle: "Curar a todo el equipo y recuperar su forma física",
    healNone: "Nadie en este equipo está lesionado",
    liftAll: "Levantar sanciones",
    bannedCount: (banned) => (banned === 1 ? "1 sancionado" : `${format(banned)} sancionados`),
    liftAllTitle: "Levantar todas las sanciones del equipo",
    liftNone: "Nadie en este equipo está sancionado",
    refreshAll: "Recuperar físico",
    refreshAllTitle:
      "Energía y ritmo de competición al máximo, y todos totalmente descansados",
    removeUnhappiness: "Quitar descontento",
    unhappyCount: (unhappy) => (unhappy === 1 ? "1 descontento" : `${format(unhappy)} descontentos`),
    removeUnhappinessTitle: "Quitar todos los motivos de descontento del equipo y poner al máximo su moral y su felicidad",
    unhappyNone: "Nadie en este equipo está descontento",
    moreLabel: "Más acciones sobre todo el equipo",
    maxMorale: "Moral al máximo",
    maxMoraleTitle: "Moral al máximo para todos",
    maxCohesion: "Cohesión al máximo",
    maxCohesionTitle: "Todos los jugadores totalmente familiarizados con el club",
    maxTactics: "Táctica al máximo",
    maxTacticsTitle: "Todos los jugadores totalmente familiarizados con la táctica del equipo",
    maxAll: "Atributos al máximo…",
    maxAllTitle:
      "Todos los atributos a 20 y HA y HP a 200 para todos (propensión a lesiones y juego sucio a 1)",
    maxAllAsk: (count) =>
      `¿Todos los atributos al máximo para ${count === 1 ? "1 jugador" : `${format(count)} jugadores`}?`,
    maxAllConfirm: "Atributos al máximo",
    minMorale: "Moral al mínimo",
    minMoraleTitle: "Moral al mínimo para todos",
    minHappiness: "Felicidad al mínimo",
    minHappinessTitle: "Moral y felicidad al mínimo para todos",
    minFitness: "Físico al mínimo",
    minFitnessTitle: "Sin energía ni ritmo de competición, y la fatiga al máximo para todos",
    minCohesion: "Cohesión al mínimo",
    minCohesionTitle: "Ningún jugador familiarizado con el club",
    minTactics: "Táctica al mínimo",
    minTacticsTitle: "Ningún jugador familiarizado con ninguna táctica",
    minAll: "Atributos al mínimo…",
    minAllTitle: "Todos los atributos a 1 y HA y HP a 1 para todos (propensión a lesiones y juego sucio a 20)",
    minAllAsk: (count) =>
      `¿Todos los atributos al mínimo para ${count === 1 ? "1 jugador" : `${format(count)} jugadores`}?`,
    minAllConfirm: "Atributos al mínimo",
    cancel: "Cancelar",

    // Lo que hizo una acción
    written: (count) =>
      count === 0
        ? "No se ha escrito ningún cambio"
        : count === 1
          ? "1 cambio escrito"
          : `${format(count)} cambios escritos`,
    refused: (name, reason) => `${name}: ${reason}`,
    undo: "Deshacer",
    undoTitle: "Volver a escribir en el juego los valores anteriores de estos cambios",

    // Capitanes
    captainShort: "C",
    viceCaptainShort: "VC",
    menuLabel: (name) => `Capitanía de ${name}`,
    menuTitle: "Capitanía",
    makeCaptain: "Nombrar capitán",
    makeViceCaptain: "Nombrar vicecapitán",
    nowCaptain: (name) => `${name} es ahora el capitán`,
    nowViceCaptain: (name) => `${name} es ahora el vicecapitán`,
    noCaptain: "Ahora nadie es capitán",
    noViceCaptain: "Ahora nadie es vicecapitán",

    // La tabla
    tableLabel: (team) => `Jugadores del equipo: ${team}`,
    columns: {
      name: "Nombre",
      position: "Pos.",
      age: "Edad",
      currentAbility: "HA",
      potentialAbility: "HP",
      condition: "Energía",
      matchSharpness: "Ritmo",
      jadedness: "Fatiga",
      morale: "Moral",
      actions: "Capitanía",
    },
    sortBy: (by) => `Ordenar por ${by}`,
    sortNames: {
      name: "nombre",
      position: "posición",
      age: "edad",
      currentAbility: "habilidad actual",
      potentialAbility: "habilidad potencial",
      condition: "energía",
      matchSharpness: "ritmo de competición",
      jadedness: "fatiga",
      morale: "moral",
    },

    // Las etiquetas tras un nombre
    injured: "Lesionado",
    injuredTitle: (count) => (count === 1 ? "1 lesión" : `${format(count)} lesiones`),
    banned: "Sancionado",
    bannedTitle: (count) => (count === 1 ? "1 sanción" : `${format(count)} sanciones`),
    onLoan: "Cedido",
    onLoanTitle: "Cedido a otro club",
    loanee: "En préstamo",
    loaneeTitle: "Aquí cedido por otro club",
    elsewhere: "En otro equipo",
    elsewhereTitle: "Juega en otro equipo del club",
  },

  game: {
    name: "Football Manager",
    storefronts: {
      gamePass: "Game Pass",
      steam: "Steam",
      epic: "Epic Games",
      unknown: "Tienda desconocida",
    },
    steamBuild: (id) => `(compilación ${id})`,
  },

  listFeedback: {
    failed: "La búsqueda falló",
    searching: "Buscando…",
    retry: "Reintentar",
    ticked: (count) => (count === 1 ? "1 seleccionado" : `${format(count)} seleccionados`),
    clearTicks: "Borrar",
    tickRow: (name) => `Seleccionar: ${name}`,
    tickShown: "Seleccionar todos los de esta página",
  },

  errors,
};
