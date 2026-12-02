import type en from "../en/devices";

export default {
  page: {
    switchTimeout: "{name}: el daemon no detectó la pantalla en su nuevo modo. Revisa las advertencias de conexión USB en el registro del daemon antes de reintentar."
  },
  hero: {
    connected: "Dispositivos conectados",
    cpu: "CPU",
    gpu: "GPU",
    cooling: "Ventiladores y bombas",
    lighting: "Iluminación",
    screens: "Pantallas",
    hardware: "Hardware conectado"
  },
  summary: {
    fanGroupOne: "{count} grupo de ventiladores",
    fanGroupMany: "{count} grupos de ventiladores",
    lcdOne: "{count} LCD",
    lcdMany: "{count} LCD",
    other: "{count} de otro tipo",
    none: "Sin dispositivos"
  },
  card: {
    capFan: "Ventilador",
    capPump: "Bomba",
    roleFanGroup: "Grupo de ventiladores · {count} ventiladores",
    roleLcdScreen: "Pantalla LCD",
    wireless: "Inalámbrico",
    serial: "N.º de serie {serial}",
    firmware: "Firmware {version}",
    ownedByOther: "Controlado por otro controlador",
    needsRebindHint: "No está siguiendo a este adaptador. Vuelve a vincularlo para recuperar el control.",
    fanRpmTitle: "RPM del ventilador: {rpms}",
    coolantTitle: "Refrigerante",
    screenTitle: "Pantalla",
    identify: "Identificar dispositivo",
    abnormal: "Anómalo",
    notAvailable: "N/D",
    fanQuantity: "Ventiladores",
    switchToLcd: "Cambiar al modo LCD",
    switchToDesktop: "Cambiar al modo escritorio",
    bindingButton: "Vinculando…",
    takeOver: "Tomar el control",
    bind: "Vincular",
    rebinding: "Volviendo a vincular…",
    rebind: "Volver a vincular",
    unbind: "Desvincular",
    takeOverTitle: "¿Tomar el control de este dispositivo?",
    takeOverContent: "Actualmente pertenece a otro controlador. Al tomar el control, se desconectará de esa PC.",
    pingFailed: "No se pudo contactar al dispositivo",
    useH264: "Usar H.264",
    useH264Hint: "Desactiva esta opción para enviar fotogramas JPEG. En algunas pantallas pueden verse más nítidos, pero consumen más ancho de banda USB.",
    h264OffHint: "H.264 está desactivado. Esta pantalla recibe fotogramas JPEG, que pueden verse más nítidos pero consumen más ancho de banda USB.",
    h264Required: "Esta pantalla no admite fotogramas JPEG en modo escritorio, por lo que siempre usa H.264.",
    status: {
      switching: "Cambiando…",
      binding: "Vinculando…",
      unbinding: "Desvinculando…",
      applying: "Aplicando…",
      otherPcOnline: "Otra PC (en línea)",
      otherPcOffline: "Otra PC (sin conexión)",
      notBound: "Sin vincular",
      needsRebind: "Requiere volver a vincular",
      telemetryError: "Error de telemetría",
      desktopMode: "Modo escritorio"
    }
  },
  history: {
    fanSpeed: "Velocidad del ventilador",
    coolant: "Líquido refrigerante",
    window: "Últimos 5 minutos",
    range: "{min} – {max}",
    summary: "{label} en los últimos 5 minutos, de {min} a {max}",
    collecting: "Recopilando lecturas…",
    noReading: "Sin lectura actual"
  },
  aio: {
    fan: "Ventilador {index}",
    controlUnavailable: "Canal de control no disponible",
    pumpMbSyncUnavailable: "La sincronización con la placa base guardada no está disponible en este dispositivo. Elige otro modo para controlar la bomba.",
    fanMbSyncUnavailable: "La sincronización con la placa base guardada no está disponible en este dispositivo. Elige otro modo para controlar este ventilador.",
    cpuTemp: "Temperatura de CPU",
    cpuLoad: "Carga de CPU",
    gpuTemp: "Temperatura de GPU",
    gpuLoad: "Carga de GPU",
    labelColor: "Color de la etiqueta",
    valueColor: "Color del valor",
    unitColor: "Color de la unidad",
    brightness: "Brillo",
    rotation: "Rotación",
    theme: "Tema",
    themeOption: "Tema {index}",
    loopInterval: "Intervalo del ciclo",
    statPump: "Bomba",
    statCoolant: "Líquido refrigerante",
    coolingSection: "Refrigeración",
    screenSection: "Pantalla",
    readoutsGroup: "Lecturas de sensores",
    lookGroup: "Apariencia de la pantalla",
    textColorsGroup: "Colores del texto"
  },
  family: {
    wirelessTx: "Adaptador transmisor inalámbrico",
    wirelessRx: "Adaptador receptor inalámbrico",
    wiredReceiver: "Controlador por cable",
    desktopMode: "{name} (modo escritorio)"
  },
  wireless: {
    operationFailed: "Falló la operación inalámbrica",
    operationPending: "La operación inalámbrica sigue pendiente. Actualiza la lista de dispositivos para comprobar su estado."
  }
} satisfies typeof en;
