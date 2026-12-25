import type en from "../../en/backend/daemon";

const messages: typeof en = {
  request: {
    invalid: "solicitud no válida: {error}",
    notAuthorized: "La solicitud no fue autorizada",
    nestedGuarded: "No se admiten solicitudes protegidas anidadas",
    incompatibleClient:
      "Los cambios requieren un cliente compatible. Actualiza la interfaz/cliente y el daemon juntos y luego reinicia correctamente el daemon seleccionado.",
    daemonChanged: "El daemon cambió o la versión de IPC es incompatible. Actualiza antes de aplicar cambios.",
    stoppedBeforeApply:
      "El daemon se detuvo antes de aplicar la solicitud. Es posible que los cambios estén guardados. Vuelve a conectarte y comprueba la configuración antes de reintentar.",
    serviceNotRunning: "El servicio del daemon no está en ejecución",
    serviceUnavailable: "el servicio del daemon no está en ejecución",
    durationNotPositive: "La duración debe ser positiva",
    deviceNotFound: "dispositivo no encontrado: {device}",
  },
  serviceStop: {
    credentialsRequired: "Para detener el servicio se requieren credenciales autenticadas del proceso solicitante",
    wrongAccount: "Solo la cuenta del propio daemon puede detener su servicio mediante IPC",
    invalidInvocation: "La invocación del servicio debe ser un ID hexadecimal de 32 caracteres distinto de cero",
    otherInvocation: "El daemon no pertenece a esta invocación del servicio. No se detuvo",
    signalFailed: "No se puede solicitar un cierre normal: {error}",
  },
  sensors: {
    tooManyCategories: "Se pueden sugerir como máximo {limit} categorías de sensores a la vez",
  },
  config: {
    notLoaded: "no hay configuración cargada",
    writeFailed: "no se pudo escribir la configuración: {error}",
    pumpSyncUnsupported: "{device} no admite sincronización de la bomba con la placa base",
    fanSyncUnsupported: "{device} no admite sincronización de ventiladores con la placa base",
  },
  fan: {
    invalidQuantities:
      "Cantidades de ventiladores ENE no válidas para {serial}: los puertos deben estar entre 0 y 3 y las cantidades entre 0 y {max}",
    quantityUnconfirmed:
      "No se confirmó el cambio de cantidad de ventiladores y aún podría completarse. Actualiza el estado del dispositivo antes de reintentar.",
    quantityStartupBusy:
      "Espera a que termine la carga de la imagen de inicio antes de cambiar la cantidad de ventiladores",
    invalidPort: "Puerto de ventilador no válido",
    controllerUnavailable: "El controlador de ventiladores no está disponible",
    quantityNotSaved: "Se aplicó la cantidad de ventiladores, pero no se pudo guardar: {error}",
  },
  rgb: {
    controllerMissing: "Controlador RGB no inicializado",
    invalidConfig: "Configuración RGB no válida: {error}",
    effectFailed: "Error del efecto RGB: {error}",
    previewFailed: "Error en la vista previa de RGB: {error}",
    directFailed: "Error de RGB directo: {error}",
    framesFailed: "Error de fotogramas RGB: {error}",
    mbSyncFailed: "Error de sincronización RGB con la placa base: {error}",
    fanDirectionFailed: "Error de dirección del ventilador: {error}",
    zoneNotFound: "no se encontró la zona {zone} en el dispositivo {device}",
    ledIndexOutOfRange: "Índice de LED {index} fuera de rango (la zona tiene {count} LED)",
  },
  presets: {
    deviceNotFound: "dispositivo {device} no encontrado",
    notFound: "no se encontró el preajuste '{name}' para {device}",
    applyZoneFailed: "no se pudo aplicar la zona {zone} del preajuste: {error}",
    writeFailed: "no se pudieron escribir los preajustes: {error}",
  },
  profiles: {
    invalidName:
      "El nombre del perfil debe ser un único nombre de archivo, sin separadores de ruta y de como máximo 250 bytes",
    notFound: "perfil '{name}' no encontrado",
    writeFailed: "no se pudo escribir el perfil: {error}",
    deleteFailed: "no se pudo eliminar el perfil: {error}",
  },
  templates: {
    writeFailed: "no se pudieron escribir las plantillas: {error}",
    copySaveRunning: "Ya se están guardando plantillas copiadas. Reintenta en breve",
    copySaveStartFailed: "No se pudo iniciar el guardado de plantillas copiadas: {error}",
    copySaveUnconfirmed:
      "No se confirmó el guardado de plantillas copiadas y aún podría completarse. Revisa las plantillas antes de reintentar",
    reloadUnconfirmed:
      "Se guardaron las plantillas, pero no se confirmó su recarga. Vuelve a conectarte y revisa la configuración",
    tooManyCopies: "Demasiadas plantillas en la selección copiada",
    duplicateCopyIds: "Los ID de las plantillas copiadas deben ser únicos",
    changedSinceCopy: "La plantilla '{id}' cambió. Vuelve a cargarla y revísala antes de guardar las rutas copiadas.",
  },
  theme3d: {
    importOwnerOnly: "Solo la cuenta que ejecuta este daemon puede importar temas 3D. Impórtalos con el servicio de usuario y luego cambia de servicio.",
    importPathInvalid: "Elige una ruta absoluta para la carpeta de temas",
    importStopping: "El daemon se está deteniendo. La importación de temas 3D no está disponible",
    importRunning: "Ya hay una importación de temas 3D en curso. Espera a que termine.",
    importFailed: "No se pudieron importar los temas 3D. {error}",
  },
  catalog: {
    inspectionRunning: "Ya se está revisando el almacenamiento multimedia. Reintenta en breve",
    inventoryIncomplete: "Inventario de almacenamiento multimedia incompleto: {error}",
    inspectionStartFailed: "No se pudo revisar el almacenamiento multimedia: {error}",
    inspectionTimedOut:
      "La revisión multimedia agotó el tiempo de espera. La limpieza sigue deshabilitada. Comprueba el acceso al almacenamiento y reintenta.",
    idTooLong: "El ID de la plantilla del catálogo supera los 128 bytes",
    stopping: "El daemon se está deteniendo. La instalación del catálogo no está disponible",
    alreadyRunning: "Ya hay una instalación del catálogo en curso. Comprueba su estado antes de reintentar.",
    startFailed: "No se pudo iniciar la instalación del catálogo: {error}",
    workerStopped:
      "El proceso del catálogo se detuvo inesperadamente. Vuelve a cargar las plantillas antes de reintentar. La publicación podría haberse completado.",
    cancelledShutdown: "Instalación del catálogo cancelada durante el cierre del daemon",
    installFailed: "falló la instalación: {error}",
    cancelledBeforeSave: "Instalación del catálogo cancelada antes de guardar durante el cierre del daemon",
    saveUnconfirmed:
      "No se pudo confirmar el guardado de la plantilla: {error}. Se conservaron los recursos verificados porque la publicación podría haberse completado. Vuelve a cargar las plantillas antes de reintentar.",
    reloadNotConfirmed:
      "La plantilla se guardó, pero el daemon se detuvo antes de recargarla. Vuelve a conectarte y revisa las plantillas antes de reintentar.",
  },
  backups: {
    alreadyRunning: "Ya hay una operación de copia de seguridad en curso. Reintenta en breve.",
    reloadNotConfirmed:
      "La copia de seguridad se restauró en disco, pero el daemon se detuvo antes de recargarla. Vuelve a conectarte y revisa la configuración",
    workerStartFailed: "No se pudo iniciar el proceso de copia de seguridad: {error}",
    unconfirmed:
      "La operación de copia de seguridad no terminó en tres segundos y aún podría completarse. Comprueba el almacenamiento de estado y vuelve a conectarte para revisar la configuración antes de reintentar",
  },
  installation: {
    setupInProgress: "La configuración del entorno de ejecución sigue en curso. Vuelve a comprobar en breve",
    checkRunning: "Ya hay una comprobación de instalación en ejecución. Vuelve a comprobar en breve",
  },
  recovery: {
    noStartupBlock: "Este LCD no tiene un bloqueo de recuperación de inicio. Actualiza su estado",
    clearNotAccepted: "El daemon se detuvo antes de aceptar el desbloqueo de recuperación",
    noFailedMedia: "No hay contenido con errores para reintentar. Actualiza su estado",
    mediaRetryQueued: "Ya hay un reintento de contenido en cola",
    mediaRetryNotAccepted: "El daemon se detuvo antes de aceptar el reintento de contenido",
    openRgbNotFailed: "OpenRGB no está activado con un error. Actualiza su estado",
    openRgbRetryQueued: "Ya hay un reintento de OpenRGB en cola",
    openRgbRetryNotAccepted: "El daemon se detuvo antes de aceptar el reintento de OpenRGB",
  },
  lcd: {
    startupUploadBusy: "Espera a que termine la carga de la imagen de inicio antes de cambiar el estado del LCD",
    brightnessOutOfRange: "El brillo del LCD debe estar entre 0 y 100",
    brightnessRequestIdTooLong: "El ID de la solicitud de brillo del LCD es demasiado largo",
    brightnessUnconfirmed: "No se confirmó la aplicación del brillo del LCD: {error}",
  },
  startupImage: {
    unsupported: "El dispositivo conectado no admite cargar una imagen de inicio",
    tooLarge: "La imagen de inicio supera el límite de datos del dispositivo",
    invalidJpeg: "JPEG de inicio no válido o demasiado grande",
    alreadyRunning: "Aún hay otra carga de imagen de inicio en curso",
    notQueued: "El daemon se detuvo; la imagen de inicio no se puso en cola",
    jobNotCurrent: "La tarea de imagen de inicio ya no es la actual",
  },
  screenMotor: {
    ownerUnknown: "No se puede verificar qué servicio controlaba el dispositivo. Reinicia el daemon antes de mover la pantalla.",
    unknownOutcome: "El motor no respondió o la respuesta no es válida. Espera a que la pantalla se detenga, despeja su recorrido y vuelve a calibrarla.",
    unknown: "Se desconoce la posición de la pantalla. Calibra primero.",
    changed: "La posición de la pantalla cambió. Vuelve a comprobar la posición inicial.",
    busy: "La pantalla ya se está moviendo.",
    stopping: "El daemon se está deteniendo.",
    disconnected: "El controlador de la pantalla se desconectó, cambió o ya no es el único conectado.",
    suspended: "El sistema se suspendió durante la operación. Comprueba la posición de la pantalla antes de continuar.",
    lostPosition: "El sistema se suspendió mientras la pantalla se movía. Se desconoce su posición.",
    controller: "Conecta un solo controlador LED HydroShift II OLED Curve.",
    missing: "La pantalla seleccionada ya no está conectada.",
    inactive: "Esta secuencia de la pantalla ya no está activa.",
    invalid: "Usa de 1 a 16 pasos con ángulos de 0 a 45°, alturas del 0 al 100% y pausas de 0 a 30000 ms.",
    startFailed: "No se pudo iniciar la operación de la pantalla. {error}",
    stayedBusy: "El motor {motor} de la pantalla siguió ocupado durante {seconds} s.",
    clearFailed: "No se pudo borrar la posición de la pantalla. {error}",
    saveFailed: "No se pudo guardar la posición de la pantalla. {error}",
    failed: "Error del motor de la pantalla: {error}",
  },
  desktop: {
    notFailed: "La pantalla de escritorio seleccionada ya no está en estado de error. Actualiza su estado.",
    retryNotQueued: "El daemon se está deteniendo. El reintento no se puso en cola",
  },
  displayMode: {
    pidUnavailable: "PID de producto del dispositivo no disponible",
    notQueued: "El daemon se está deteniendo. El cambio de modo no se puso en cola",
    unsupported: "el dispositivo no admite cambiar el modo de pantalla",
  },
  preview: {
    templateCatalogBusy: "La revisión del catálogo está ocupada. Reintenta la vista previa de esta plantilla en breve",
    renderFailed: "falló la generación de la vista previa: {error}",
    assetFailed: "falló la creación del recurso de vista previa: {error}",
    sensorEntryRequired: "La vista previa de sensor requiere una entrada LCD de medidor de sensor",
    sensorSizeInvalid: "El tamaño de la vista previa de sensor debe estar entre 1 y {max} píxeles",
    sensorSettingsRequired: "La vista previa de sensor requiere ajustes del sensor",
    sensorCatalogBusy: "La revisión del catálogo está ocupada. Reintenta la vista previa de este sensor en breve",
    sensorNoFrame: "La vista previa de sensor no generó ningún fotograma",
    sensorFailed: "Falló la vista previa de sensor: {error}",
  },
  pixelClean: {
    requestExpired: "La solicitud de limpieza de píxeles caducó",
    startTimeout: "se agotó el tiempo de espera al iniciar la limpieza de píxeles: {error}",
    stopTimeout: "se agotó el tiempo de espera al detener la limpieza de píxeles: {error}",
    sessionIdRequired: "se requiere session_id",
    preparationExpired: "Preparación de limpieza de píxeles desconocida o caducada",
    groupRecoveryRunning: "La recuperación del grupo LCD sigue en curso",
    startupUploadRunning: "La carga de la imagen de inicio sigue en curso",
    mediaPreparationBusy:
      "Espera a que termine la preparación del contenido LCD antes de iniciar la limpieza de píxeles",
    preparationPending: "Hay otra preparación de limpieza de píxeles pendiente",
    targetsBusy: "Las pantallas LCD de destino están ocupadas. Reintenta en breve.",
    lcdNotInitialized:
      "La inicialización del LCD no ha terminado. Revisa el Estado de la instalación antes de iniciar la limpieza de píxeles.",
    tooManyConcurrent: "Se pueden limpiar como máximo 16 LCD a la vez",
    noMatchingTargets: "Ningún LCD activo coincide con la solicitud",
    tooManyTargets: "La limpieza de píxeles admite como máximo 16 destinos por solicitud",
    sessionIdFailed: "Al crear el ID de sesión de limpieza de píxeles: {error}",
    preparationStartFailed: "Al iniciar la preparación de limpieza de píxeles: {error}",
    unknownPreparation: "Preparación de limpieza de píxeles desconocida",
    notReady: "La limpieza de píxeles no está lista",
    lcdDisconnected: "El LCD se desconectó durante la preparación. Se conservó la sesión anterior.",
    lcdChanged: "El LCD cambió durante la preparación. Se conservó la sesión anterior.",
  },
  wireless: {
    queueFull: "la cola de operaciones inalámbricas está llena",
    idsExhausted: "se agotaron los ID de operaciones inalámbricas",
    operationNotFound: "operación inalámbrica no encontrada o caducada",
    invalidMac: "dirección MAC inalámbrica no válida",
    invalidDeviceId: "formato de device_id no válido",
    queueDisconnected: "la cola de comandos inalámbricos está desconectada",
    noDevice: "no se encontró ningún dispositivo inalámbrico",
    bindingLocked: "La vinculación inalámbrica está bloqueada. Desbloquéala para vincular o desvincular dispositivos.",
  },
};

export default messages;
