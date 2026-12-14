import type en from "../../en/backend/gui";

const messages: typeof en = {
  compatibility: {
    versionMismatch:
      "Los cambios están deshabilitados: la interfaz/cliente {client} y el daemon {daemon} deben tener versiones coincidentes. Actualiza ambos y reinicia correctamente el daemon seleccionado.",
    noChecks:
      "Los cambios están deshabilitados: este daemon no tiene comprobaciones de compatibilidad. Actualiza ambas aplicaciones y reinicia correctamente el daemon seleccionado.",
    unreported:
      "Los cambios están deshabilitados: este daemon no puede informar su compatibilidad. Actualiza ambas aplicaciones y reinicia correctamente el daemon seleccionado.",
  },
  themeImport: {
    failed: "No se pudieron importar los temas 3D. {error}",
    serviceBusy: "Espera a que termine la operación del servicio antes de importar temas.",
    userLibraryRequired: "La importación requiere la biblioteca de temas del usuario actual.",
    mainWindowRequired: "Abre la biblioteca de temas en la ventana principal.",
    alreadyImporting: "Ya hay una importación de temas en curso.",
    daemonChanged: "El daemon cambió. Actualiza la biblioteca y vuelve a intentarlo.",
  },
  ipc: {
    connectFailed: "no se puede conectar con el daemon en {path}: {error}",
    responseFailed:
      "Falló la respuesta del daemon. No se reintentó la solicitud porque puede haberse aplicado: {error}",
    noCandidates: "no hay sockets candidatos del daemon",
    guardSupplied: "El backend de la interfaz proporciona las comprobaciones de compatibilidad",
    compatibilityUnverified: "No se puede verificar la compatibilidad del daemon: {error}",
    daemonChanged: "El daemon cambió. Revisa la configuración copiada antes de guardar",
    unsupportedRequest: "Solicitud no compatible: {error}",
    serviceBusy: "Espera a que termine la operación de servicio antes de cambiar la configuración del daemon.",
  },
  service: {
    progressDisappeared:
      "El progreso del servicio desapareció. Vuelve a comprobar los servicios reales antes de reintentar.",
    progressUnreadable: "No se puede leer el progreso del servicio: {error}",
    closeEditor: "Guarda y cierra el editor de plantillas antes de administrar los servicios.",
    busy: "Hay otra acción de servicio en curso.",
    observeFailed: "No se puede consultar el progreso del servicio: {error}",
    replaced: "Otra operación reemplazó este registro de progreso. Vuelve a comprobar los servicios reales.",
    observeSwitchFailed: "No se puede consultar el progreso del cambio: {error}",
    switchProgressDisappeared: "El progreso del cambio desapareció. Vuelve a comprobar antes de reintentar.",
    switchReplaced: "Otro cambio reemplazó el registro de progreso. Vuelve a comprobar los servicios reales.",
    hostSupportInstalled: "Integración con el anfitrión instalada. Elige el modo de servicio que quieres iniciar.",
    submissionInterrupted:
      "Se interrumpió el envío desde la interfaz. Vuelve a comprobar el progreso independiente del servicio antes de reintentar.",
    editorBlocked: "Espera a que termine la operación de servicio antes de abrir el editor de plantillas.",
  },
  installation: {
    cacheUnavailable: "La caché de instalación no está disponible",
    alreadyRunning: "Ya hay una comprobación de instalación en curso. Vuelve a intentarlo en breve.",
  },
  curveFiles: {
    unreadable: "No se puede leer el archivo de curvas de ventilador: {error}",
    tooLarge: "El archivo de curvas de ventilador supera los 64 KB",
    malformed: "El archivo de curvas de ventilador no es válido: {error}",
    wrongFormat: "Este archivo de curvas de ventilador no es de Lian Li Linux",
    unsupportedVersion: "La versión {version} del archivo de curvas de ventilador no es compatible",
    curveCount: "Un archivo admite de 1 a {max} curvas. Este tiene {count}.",
    unnamed: "Una curva del archivo no tiene nombre",
    reservedName: "«{name}» es un nombre reservado para un modo de ventilador",
    pointCount: "«{name}» necesita de 1 a {max} puntos",
    nameTooLong: "«{name}» supera los {max} caracteres",
    pointRange: "«{name}» tiene un punto fuera del intervalo de 0 a 120 °C o de 0 a 100 %",
    writeFailed: "No se puede guardar el archivo de curvas de ventilador: {error}",
    mainWindow: "Exporta e importa curvas de ventilador desde la ventana principal",
  },
  diagnostics: {
    previewMainWindow: "Abre la exportación de diagnóstico desde la ventana principal",
    saveMainWindow: "Guarda las exportaciones de diagnóstico desde la ventana principal",
    logsMainWindow: "Elige los registros del daemon desde la ventana principal",
    previewRunning: "Aún se está generando otra vista previa de diagnóstico",
    selectDaemonLogs: "Selecciona registros del daemon. Los del proceso de sesión por sí solos no bastan",
    previewTimedOut:
      "La vista previa de diagnóstico agotó el tiempo de espera. Repara el acceso al journal y vuelve a intentarlo: {error}",
    previewChanged: "La vista previa cambió. Genérala y revísala de nuevo antes de guardar",
    logsRequired:
      "Se requieren registros del daemon. Restablece el acceso al journal y genera otra vista previa antes de guardar",
  },
  managedImport: {
    daemonChanged: "El daemon conectado cambió. Revisa la selección antes de copiar",
    submissionPending: "Ya hay un envío de importación pendiente",
    serviceBusy: "Espera a que termine la operación de servicio antes de importar contenido",
    updateDaemon: "Actualiza el daemon antes de copiar los recursos de plantillas personalizadas",
    unknownMode: "El modo del daemon es desconocido. Vuelve a conectarte antes de importar",
    noResult: "No hay ningún resultado de importación registrado",
    replaced: "Esta importación está activa o fue reemplazada. Vuelve a comprobar el progreso",
    unverified: "La importación no tiene un resultado verificado",
  },
  mediaPreview: {
    relativePath: "La vista previa necesita una ruta absoluta al contenido",
    unsupportedType: "Este tipo de archivo no se puede previsualizar",
    openFailed: "No se puede abrir el contenido: {error}",
    inspectFailed: "No se puede revisar el contenido: {error}",
    notFile: "La vista previa necesita un archivo normal",
    tooLarge: "El archivo es demasiado grande para previsualizarlo",
    readFailed: "No se puede leer el contenido: {error}",
  },
  startupImage: {
    unsupportedExtension: "Elige una imagen estática PNG, JPEG o BMP",
    openFailed: "Al abrir la imagen de inicio: {error}",
    notFile: "Elige un archivo de imagen normal",
    tooLarge: "La imagen supera los 8 MiB",
    emptyOrTooLarge: "Elige una imagen que no esté vacía y ocupe menos de 8 MiB",
    notImage: "El archivo seleccionado no es una imagen PNG, JPEG o BMP",
  },
  externalLink: {
    httpsOnly: "Solo se pueden abrir enlaces https",
    hostSpawnMissing:
      "host-spawn no está instalado en este contenedor. Ejecuta distrobox-host-exec true una vez dentro del contenedor y vuelve a intentarlo",
    startFailed: "No se puede iniciar xdg-open: {error}",
    launcherFailed: "xdg-open falló ({status})",
    checkFailed: "No se puede comprobar xdg-open: {error}",
    portalFailed: "El portal de escritorio falló ({portal}); {error}",
  },
};

export default messages;
