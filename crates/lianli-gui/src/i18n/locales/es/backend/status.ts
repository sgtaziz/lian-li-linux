import type en from "../../en/backend/status";

const messages: typeof en = {
  media: {
    themeH264Disabled: "H.264 está desactivado para esta pantalla. El video se reproduce sin indicadores. Activa H.264 para restaurar el tema 3D.",
    themeVideoOnly: "Falta el tema 3D en la biblioteca de este servicio. El video se reproduce sin indicadores. Importa el tema para este servicio y vuelve a intentarlo.",
    preparationStopped:
      "La preparación del contenido se detuvo sin producir un resultado. Guarda de nuevo para reintentar.",
    initializationFailed:
      "Falló la inicialización del LCD: {error}. Reinicia el daemon para reintentar la inicialización.",
    attachmentFailed: "No se pudo asociar el contenido: {error}",
    h264Unavailable: "H.264 no disponible. Se usa JPEG: {error}",
    jpegTransferFailed: "Falló la transferencia JPEG: {error}",
    h264FileTransferFailed: "Falló la transferencia del archivo H.264: {error}",
    liveH264TransferFailed: "Falló la transferencia H.264 en vivo: {error}",
    h264PlaybackFailed:
      "Falló la reproducción H.264. Revisa los registros del daemon y luego usa Reintentar contenido con errores en Estado de la instalación.",
    jpegRenderingFailed:
      "Falló el renderizado JPEG. Revisa los registros del daemon y luego usa Reintentar contenido con errores en Estado de la instalación.",
    frameTransferFailed: "Falló la transferencia de fotogramas LCD: {error}",
    recoveryGaveUp:
      "La recuperación automática del LCD se detuvo tras {attempts} intentos. Usa Reintentar contenido con errores en Estado de la instalación. {error}",
    transferInterrupted: "Se interrumpió la transferencia de paquetes LCD",
    usbTransferFailed: "Falló la transferencia USB después de tres intentos: {error}",
    playbackFailed: "Falló la reproducción de contenido: {error}",
  },
  brightness: {
    initializationFailed: "Falló la inicialización del LCD: {error}",
    writeFailed: "No se pudo escribir el brillo del LCD: {error}",
    lcdRemoved: "Se retiró el LCD antes de aplicar el brillo",
  },
  startupImage: {
    recovery:
      "La reproducción se pausó tras una carga interrumpida. Borra la recuperación en Estado de la instalación o reinicia el daemon. Apaga y enciende la pantalla si sigue sin responder.",
    failedWithRecovery:
      "{error}. La reproducción se pausó tras una carga interrumpida. Borra la recuperación en Estado de la instalación o reinicia el daemon. Apaga y enciende la pantalla si sigue sin responder.",
    workerFailed:
      "Falló el proceso de carga de inicio. La reproducción se pausó tras una carga interrumpida. Borra la recuperación en Estado de la instalación o reinicia el daemon. Apaga y enciende la pantalla si sigue sin responder.",
    busy: "Hay otra operación LCD en curso",
    stopPixelCleaning: "Detén la limpieza de píxeles antes de cargar una imagen de inicio",
    waitForMedia: "Espera a que termine la preparación del contenido LCD",
    targetsBusy: "Las pantallas LCD de destino están ocupadas",
    configureLiveImage:
      "Configura una imagen en vivo para este LCD en la configuración de LCD antes de cargar su imagen de inicio",
    identityChanged: "La identidad o las dimensiones del LCD cambiaron; actualiza los dispositivos",
    lcdNotInInventory: "El LCD ya no está en el inventario USB actual",
    flexTopologyUnavailable: "La topología USB superior del Flex LCD no está disponible",
    connectFlexReceiver: "Conecta el receptor Flex LCD correspondiente al mismo concentrador USB antes de cargar",
    flexReceiverAmbiguous: "La topología del receptor Flex es ambigua; no se inició la carga de inicio",
    flexReceiverGone: "El receptor Flex ya no está disponible",
    workerRejectedTarget: "El proceso de imagen de inicio no aceptó el destino",
    h2Required: "Se requiere un HydroShift II Circle o Square vinculado",
    switchH2ToLcd: "Cambia H2 del modo escritorio al modo LCD antes de cargar una imagen de inicio",
    h2CapabilityUnavailable: "La función de imagen inalámbrica H2 no está disponible",
    h2NotConfirmed: "H2 no confirmó el modo de pantalla inalámbrica",
    h2WorkerRejectedTarget: "El proceso de imagen inalámbrica H2 no aceptó el destino",
    h2IdentityPending:
      "La correspondencia de identidad USB e inalámbrica de H2 aún no está disponible. Espera a recibir telemetría del dispositivo y reintenta",
    h2IdentityDuplicate: "Varias pantallas USB informan la misma identidad inalámbrica H2",
  },
  backups: {
    notRegularFile: "La copia de seguridad no es un archivo normal",
    mustBeRegularFile:
      "La copia de seguridad debe ser un archivo normal, no un enlace simbólico ni un archivo especial",
    tooLarge: "La copia de seguridad supera los 16 MiB",
    notUtf8: "La copia de seguridad no es UTF-8. El texto no válido se muestra con caracteres de reemplazo",
    warningsOmitted: "Se omitieron advertencias de configuración adicionales",
    changedAfterPreview: "La copia de seguridad cambió después de la vista previa. Revísala de nuevo",
    stateNotRegularFile: "El estado debe ser un archivo normal",
    stateTooLarge: "El estado supera los 16 MiB",
    unsupportedProfileSchema: "Versión del esquema de perfil no compatible",
    profileNameMismatch: "El nombre del perfil no coincide con el nombre del archivo de respaldo",
    invalidProfileName: "Nombre de copia de seguridad del perfil no válido",
    profileDirectoryTooLarge: "El directorio de perfiles supera el límite de búsqueda de 512 entradas",
    tooManyProfiles: "Demasiados archivos de respaldo de perfiles",
  },
  config: {
    tooLarge: "La configuración supera los 16 MiB",
    duplicateLcdSerial: "Se quitó la entrada LCD duplicada del número de serie '{serial}'",
    duplicateLcdSerialKeptPrefixed:
      "Se quitó la entrada LCD duplicada del número de serie '{serial}' (se conservó la forma con prefijo hid:)",
    lcdEntryMissingIdentity: "A la entrada LCD le faltan 'index' y 'serial'",
    duplicateLcdEntry: "Entrada LCD duplicada '{identifier}'",
  },
  catalog: {
    legacyDirectory:
      "Directorio de catálogo antiguo o instalado manualmente. La limpieza automática no está disponible porque no tiene un comprobante de propiedad compatible. Las plantillas existentes pueden seguir usando estos archivos.",
    selectDirectory: "Selecciona un único nombre de directorio multimedia",
    reviewRunning: "Ya hay una revisión de contenido en curso. Espera antes de revisar otro directorio",
    reviewWorkerStopped: "El proceso de revisión de contenido se detuvo inesperadamente",
    reviewStartFailed: "No se pudo iniciar la revisión del contenido: {error}",
    reviewReplaced: "La revisión del contenido fue reemplazada o el daemon se reinició. Vuelve a revisar el directorio",
    assetsReferenced:
      "Hay referencias a los recursos multimedia. Consérvalos y vuelve a revisarlos después de quitar las referencias",
    reviewMissing: "La revisión del contenido está en curso, fue reemplazada o no existe. Vuelve a revisar",
    reviewAgain: "Vuelve a revisar los archivos multimedia antes de eliminarlos",
    removalWorkerStopped:
      "El proceso de eliminación multimedia se detuvo inesperadamente. Revisa los archivos restantes",
    removalStartFailed: "No se pudo iniciar la eliminación multimedia: {error}",
  },
  openRgb: {
    portInUse: "El puerto {port} ya está en uso",
    bindFailed: "No se pudo abrir el puerto {port}: {error}",
    stopped: "OpenRGB se detuvo. Revisa los registros del daemon y luego reintenta OpenRGB.",
  },
  desktop: {
    workerExited: "El proceso de escritorio terminó sin informar un resultado",
    setupFailed: "Falló la configuración del escritorio: {reason}",
  },
  mediaAccess: {
    savedMedia: "contenido guardado de {lcd}",
    savedSensorFont: "fuente de sensor guardada de {lcd}",
    sensorBackground: "fondo de sensor de {lcd}",
    sensorFont: "fuente de sensor de {lcd}",
    templateBackground: "Fondo de la plantilla '{template}'",
    templateWidget: "Elemento '{widget}' de la plantilla '{template}'",
    lcdTemplateBackground: "{lcd}: fondo de la plantilla '{template}'",
    lcdTemplateWidget: "{lcd}: elemento '{widget}' de la plantilla '{template}'",
    noMediaPath: "{lcd} no tiene una ruta de contenido",
    noTemplateId: "{lcd} no tiene un ID de plantilla",
    missingTemplate: "{lcd} hace referencia a la plantilla inexistente '{template}'",
    notRegularFile: "El recurso no es un archivo normal",
    tooManyDependencies: "Demasiadas dependencias multimedia que comprobar",
    requestTooLarge: "La solicitud de acceso multimedia supera 1 MiB",
    checkRunning: "Aún hay otra comprobación de acceso multimedia en curso. Vuelve a comprobar en breve.",
    checkTimedOut:
      "La comprobación de acceso multimedia no terminó. El almacenamiento podría no estar disponible. Repáralo y vuelve a comprobar.",
  },
  pixelClean: {
    preparationCancelled: "Preparación cancelada",
    budgetExceeded: "La preparación de la limpieza de píxeles supera el límite de 64 MiB",
    preparationPanicked: "El proceso de preparación de limpieza de píxeles sufrió un fallo interno",
    preparingFailed: "Al preparar {device}: {error}",
  },
};

export default messages;
