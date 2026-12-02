import type en from "../en/fans";

export default {
  page: {
    fanCurves: "Curvas de ventilación",
    deleteCurve: "Eliminar curva",
    deleteCurveTitle: "¿Eliminar curva?",
    deleteCurveContent: "Se eliminará \"{name}\" de forma permanente.",
    deleteCurveInUseContent: "Hay ventiladores o bombas que usan «{name}». Si eliminas esa curva, funcionarán al 100 % hasta que elijas otra velocidad.",
    curveFallbackName: "Curva",
    newCurveName: "Nueva curva",
    name: "Nombre",
    curveNamePlaceholder: "Nombre de la curva",
    curveNameEmpty: "La curva necesita un nombre.",
    curveNameTaken: "Ya hay otra curva con el nombre «{name}».",
    curveNameReserved: "«{name}» es un nombre reservado para un modo de ventilador. Elige otro nombre.",
    curveNameTooLong: "El nombre de la curva puede tener hasta {max} caracteres.",
    temperatureSource: "Fuente de temperatura",
    customCommand: "Comando personalizado",
    commandPlaceholder: "p. ej., {command}",
    usedBy: "Usada por",
    usedBySeparator: ", ",
    curveUserOneFan: "{label} ({count} ventilador)",
    curveUserFans: "{label} ({count} ventiladores)",
    curveUserOffline: "{device} (sin conexión)",
    unknownDevice: "Dispositivo desconocido",
    noFansUseCurve: "Ningún ventilador usa esta curva",
    noCurves: "No hay curvas de ventilador. Haz clic en «Agregar» para partir de una plantilla o de una curva en blanco.",
    fanSpeedAssignments: "Asignación de velocidades de ventilación",
    allFans: "Todos los ventiladores",
    useForAllFans: "Usar para todos los ventiladores",
    applyAllTitle: "¿Aplicar a todos los ventiladores?",
    applyAllContent: "Todos los ventiladores de abajo usarán «{mode}» en lugar de su configuración actual. Guarda los cambios para aplicarlo.",
    controller: "Controlador",
    updateInterval: "Intervalo de actualización",
    temperatureHysteresis: "Cambio mín. de temperatura",
    temperatureHysteresisHint: "Ignorar cambios de temperatura menores que este valor",
    speedHysteresis: "Cambio mín. de velocidad",
    speedHysteresisHint: "Ignorar cambios de velocidad menores que este valor"
  },
  curveEditor: {
    temperatureAxis: "Temperatura (°C)",
    speedAxis: "Velocidad (%)",
    hint: "Haz clic para agregar puntos. Arrastra para moverlos. Haz doble clic para eliminarlos."
  },
  templates: {
    quiet: "Silencioso",
    standard: "Estándar",
    highSpeed: "Alta velocidad",
    fullSpeed: "Velocidad máxima",
    blank: "Curva en blanco"
  },
  history: {
    undo: "Deshacer (Ctrl+Z)",
    redo: "Rehacer (Ctrl+Shift+Z)"
  },
  curveFiles: {
    export: "Exportar…",
    import: "Importar…",
    importConfirm: "Importar",
    exportTitle: "Exportar curvas de ventilador",
    importTitle: "Importar curvas de ventilador",
    filter: "Curvas de ventilador (JSON)",
    exported: "Se exportaron las curvas de ventilador.",
    confirmTitle: "¿Importar estas curvas de ventilador?",
    points: "Puntos: {count}",
    renamed: "Nombre anterior: {name} · puntos: {count}",
    sensorNote: "Solo se importan los nombres y los puntos. Como no se importan sensores ni comandos personalizados, cada curva empieza con el sensor predeterminado. Elige un sensor después de importar.",
    imported: "Se importaron las curvas de ventilador. Guarda los cambios para conservarlas."
  },
  groupCard: {
    fanCount: "{count} ventiladores",
    portCount: "{count} puertos",
    all: "Todos",
    mixed: "Mixto",
    fanSlot: "Ventilador {index}",
    portSlot: "Puerto {index}",
    fanSpeedTooltip: "Velocidad del ventilador {index}",
    pwmSource: "Fuente PWM",
    pwmSourcePlaceholder: "Selecciona el conector PWM de la placa base",
    pwmSourceHint: "Los ventiladores funcionan a máxima velocidad si la fuente seleccionada no está disponible.",
    modeCurve: "Curva",
    modeFixed: "Fija",
    modeMbSync: "Placa madre",
    noCurves: "Crea primero una curva de ventilador",
    curveUnavailable: "Crea una curva para poder usar este modo.",
    mbUnavailable: "El modo Placa madre no está disponible. Este dispositivo no puede sincronizarse por sí solo con la placa madre y no se encontraron conectores de ventilador que pueda seguir.",
    allModesLabel: "Modo de velocidad para todos los ventiladores de {device}",
    speedModeLabel: "Modo de velocidad de {slot}",
    fixedSpeedLabel: "Velocidad fija de {slot}",
    mbFollowing: "Siguiendo al conector de ventilador de la placa madre",
    mbFollowingSource: "Siguiendo al conector PWM seleccionado de la placa madre",
    deviceControlled: "Controlado por el propio dispositivo",
    mbPortWide: "La sincronización con la placa madre se aplica a todo el controlador. Todos sus ventiladores siguen el mismo conector."
  },
  sensorLost: {
    title: "{name} no tiene lectura de temperatura.",
    body: "Los ventiladores y las bombas que usan esta curva funcionan a velocidad máxima hasta que el sensor vuelva a responder.",
    check: "Revisar sensor",
    chipTitle: "Sin lectura de temperatura. Los ventiladores y las bombas de esta curva funcionan a velocidad máxima.",
    slot: "Velocidad máxima, sin lectura",
    navTitle: "Una curva de ventilador no tiene lectura de temperatura"
  },
  live: {
    rightNow: "Ahora",
    marker: "{temp} °C → {speed}%",
    estimate: "Temperatura en vivo y velocidad que indica esta curva, incluidos los cambios sin guardar",
    sourceChanged: "Guarda los cambios para ver la lectura en vivo del sensor que acabas de elegir.",
    notInUse: "No hay una lectura en vivo para esta curva.",
    fallback: "Sin lectura de temperatura. Los ventiladores y las bombas de esta curva funcionan a velocidad máxima hasta que se recupere la lectura.",
    defaultSource: "Predeterminado: zona térmica 0",
    defaultSourceHint: "Como no se eligió un sensor, el servicio lee la zona térmica 0. Elige el sensor de tu CPU o GPU para obtener una lectura más precisa.",
    allFansCurveTitle: "Usar la curva seleccionada ({name}) para todos los ventiladores",
    allFansMbTitle: "La sincronización con la placa madre se elige por dispositivo"
  },
  points: {
    title: "Puntos de la curva",
    hint: "Escribe aquí los valores exactos o arrastra los puntos en la gráfica.",
    point: "Punto {index}",
    temperature: "Temperatura",
    speed: "Velocidad",
    temperatureLabel: "Temperatura del punto {index}",
    speedLabel: "Velocidad del punto {index}",
    add: "Agregar punto",
    limit: "Una curva admite hasta {max} puntos. Elimina uno para agregar otro.",
    remove: "Eliminar punto {index}",
    duplicate: "Los puntos con borde rojo tienen la misma temperatura. Asigna una temperatura distinta a cada uno."
  },
  speedMode: {
    curve: "Curva: {name}",
    constantPwm: "PWM constante",
    mbSync: "Sincronización con la placa base",
    mbSyncSource: "Sincronización con la placa base ({source})"
  },
  sensorOptions: {
    customCommand: "Comando personalizado",
    sensorFallback: "sensor"
  }
} satisfies typeof en;
