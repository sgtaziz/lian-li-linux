import type en from "../en/shell";

const messages: typeof en = {
  header: {
    switchToLight: "Cambiar al tema claro",
    switchToDark: "Cambiar al tema oscuro",
    refreshing: "Actualizando…",
    refreshNow: "Actualizar ahora",
    saveFailed: "No se pudo guardar: {error}",
    saved: "Cambios guardados",
  },
  loading: "Conectando con el servicio…",
  unsaved: {
    title: "Hay cambios sin guardar.",
    body: "Guarda los cambios para conservarlos cuando se reinicie la app o el servicio.",
    shortcut: "Presiona {keys} para guardar",
    pageHasChanges: "Esta página tiene cambios sin guardar",
    closeTitle: "¿Guardar los cambios antes de cerrar?",
    closeBody:
      "Si cierras sin guardar, perderás los cambios. La vista previa de iluminación puede permanecer activa en tus dispositivos hasta que guardes o se reinicie el servicio.",
    closeDiscard: "Cerrar sin guardar",
    closeSave: "Guardar y cerrar",
  },
  pageSubtitle: {
    devices: "Todo lo que Lian Li Linux puede detectar y controlar",
    lcd: "Pantallas, contenido multimedia e indicadores de sensores",
    fans: "Curvas y velocidad de cada ventilador",
    rgb: "Efectos y colores de cada dispositivo de iluminación",
    aio: "Bomba, ventiladores del enfriador e iluminación",
    settings: "Apariencia, idioma y servicios",
    installation: "Comprobaciones del servicio, permisos y configuración del sistema",
  },
  emptyState: {
    daemonTitle: "No se puede conectar con el servicio",
    daemonBody:
      "Lian Li Linux necesita su servicio en segundo plano para controlar el hardware. Si no hay un servicio activo, elige uno de usuario o del sistema en Configuración. Si ya hay uno activo, ejecuta el Diagnóstico de Instalación o consulta la guía de solución de problemas.",
    chooseService: "Elige un servicio",
    troubleshooting: "Guía de solución de problemas",
    devicesTitle: "No se encontraron dispositivos",
    devicesBody: "Ejecutar Diagnóstico de Instalación",
    runHealth: "Ejecutar Diagnóstico de Instalación",
    goDevices: "Ir a Dispositivos",
    lcdTitle: "No hay pantallas LCD",
    lcdBody:
      "Ningún dispositivo conectado tiene pantalla. Los controles de ventiladores, iluminación y refrigeración líquida están en sus respectivas páginas.",
    fansTitle: "No hay controladores de ventiladores",
    fansBody:
      "No hay controladores de ventiladores disponibles en esta página. Las bombas y los ventiladores de refrigeración líquida están en la página AIO.",
    rgbTitle: "No hay dispositivos de iluminación",
    rgbBody:
      "Ningún dispositivo conectado tiene iluminación controlable. Los controles de ventiladores, pantallas y refrigeración líquida están en sus respectivas páginas.",
    aioTitle: "No hay enfriadores AIO",
    aioBody:
      "No hay ningún enfriador AIO conectado. Los ventiladores de otros controladores están en la página Ventiladores.",
  },
  tray: {
    connected: "Servicio conectado · {summary}",
    offline: "No se puede conectar con el servicio",
    sensorLost: "Sin lectura de temperatura: {name}",
    tooltipConnected: "Lian Li Linux: conectado",
    tooltipOffline: "Lian Li Linux: sin conexión con el servicio",
    open: "Abrir Lian Li Linux",
    quit: "Salir",
  },
  sidebar: {
    connected: "Conectado",
    lastSeen: "Última conexión: {summary}",
    connectedTitle: "Conectado: {summary}",
    offlineTitle: "Sin conexión. Última detección: {summary}",
  },
  installationNotice: {
    title: "Revisa tu instalación",
    intro:
      "Algunas comprobaciones requieren atención. Puedes revisarlas en cualquier momento en Estado de la instalación.",
    waitingTitle: "Esperando al daemon",
    waitingBody:
      "Abre Configuración para administrar los servicios. Si el daemon está iniciándose, espera y pulsa Volver a comprobar.",
    allPass: "Estas comprobaciones de instalación ya se completaron correctamente.",
    later: "Más tarde",
    recheck: "Volver a comprobar",
    openGuide: "Abrir guía",
    reviewChecks: "Revisar comprobaciones",
  },
  updateNotice: {
    title: "Lian Li Linux {version} está disponible",
    releaseNotes: "Ver notas de la versión",
  },
  wirelessNotice: {
    transmitterTitle: "El transmisor inalámbrico dejó de responder",
    transmitterBody:
      "Desconecta el transmisor inalámbrico y vuelve a conectarlo. Los intentos de reiniciarlo por software fallaron. Los ventiladores y las bombas inalámbricos mantienen su última velocidad hasta que el transmisor vuelva a responder.",
    receiverTitle: "El receptor inalámbrico dejó de responder",
    receiverBody:
      "Desconecta el receptor inalámbrico y vuelve a conectarlo. Los intentos de reiniciarlo por software fallaron. Los ventiladores y las bombas inalámbricos mantienen su última velocidad hasta que el receptor vuelva a responder.",
  },
  compatibilityNotice: {
    title: "Cambios deshabilitados",
  },
  editableName: {
    renameDevice: "Cambiar el nombre de este dispositivo",
    deviceName: "Nombre del dispositivo",
  },
  externalLink: {
    openFailedCopied: "No se pudo abrir el enlace: {error}. Se copió al portapapeles.",
    openFailed: "No se pudo abrir el enlace: {error}. {url}",
  },
  download: {
    timedOut: "La descarga agotó el tiempo de espera. Revisa tu conexión y vuelve a intentarlo",
    tooLarge: "La descarga supera los {limit} bytes",
    noBody: "El contenido de la descarga no está disponible",
  },
  config: {
    copiedTemplateChanged:
      "Una plantilla copiada cambió en otra ventana. Vuelve a cargar y revisa la importación antes de guardar.",
    lcdNotConfirmed:
      "Se guardaron las plantillas copiadas, pero no se confirmó la configuración del LCD. Vuelve a guardar o a cargar para revisar la configuración. {error}",
    previousImportPending: "Primero guarda o vuelve a cargar la selección copiada anterior.",
  },
};

export default messages;
