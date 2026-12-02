import type en from "../en/backend";

export default {
  daemon: {
    request: {
      invalid: "solicitud no válida: {error}",
      notAuthorized: "La solicitud no fue autorizada",
      nestedGuarded: "No se admiten solicitudes protegidas anidadas",
      incompatibleClient: "Los cambios requieren un cliente compatible. Actualiza la interfaz/cliente y el daemon juntos y luego reinicia correctamente el daemon seleccionado.",
      daemonChanged: "El daemon cambió o la versión de IPC es incompatible. Actualiza antes de aplicar cambios.",
      stoppedBeforeApply: "El daemon se detuvo antes de aplicar la solicitud. Es posible que los cambios estén guardados. Vuelve a conectarte y comprueba la configuración antes de reintentar.",
      serviceNotRunning: "El servicio del daemon no está en ejecución",
      serviceUnavailable: "el servicio del daemon no está en ejecución",
      durationNotPositive: "La duración debe ser positiva",
      deviceNotFound: "dispositivo no encontrado: {device}"
    },
    serviceStop: {
      credentialsRequired: "Para detener el servicio se requieren credenciales autenticadas del proceso solicitante",
      wrongAccount: "Solo la cuenta del propio daemon puede detener su servicio mediante IPC",
      invalidInvocation: "La invocación del servicio debe ser un ID hexadecimal de 32 caracteres distinto de cero",
      otherInvocation: "El daemon no pertenece a esta invocación del servicio. No se detuvo",
      signalFailed: "No se puede solicitar un cierre normal: {error}"
    },
    sensors: {
      tooManyCategories: "Se pueden sugerir como máximo {limit} categorías de sensores a la vez"
    },
    config: {
      notLoaded: "no hay configuración cargada",
      writeFailed: "no se pudo escribir la configuración: {error}",
      pumpSyncUnsupported: "{device} no admite sincronización de la bomba con la placa base",
      fanSyncUnsupported: "{device} no admite sincronización de ventiladores con la placa base"
    },
    fan: {
      invalidQuantities: "Cantidades de ventiladores ENE no válidas para {serial}: los puertos deben estar entre 0 y 3 y las cantidades entre 0 y {max}",
      quantityUnconfirmed: "No se confirmó el cambio de cantidad de ventiladores y aún podría completarse. Actualiza el estado del dispositivo antes de reintentar.",
      quantityStartupBusy: "Espera a que termine la carga de la imagen de inicio antes de cambiar la cantidad de ventiladores",
      invalidPort: "Puerto de ventilador no válido",
      controllerUnavailable: "El controlador de ventiladores no está disponible",
      quantityNotSaved: "Se aplicó la cantidad de ventiladores, pero no se pudo guardar: {error}"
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
      ledIndexOutOfRange: "Índice de LED {index} fuera de rango (la zona tiene {count} LED)"
    },
    presets: {
      deviceNotFound: "dispositivo {device} no encontrado",
      notFound: "no se encontró el preajuste '{name}' para {device}",
      applyZoneFailed: "no se pudo aplicar la zona {zone} del preajuste: {error}",
      writeFailed: "no se pudieron escribir los preajustes: {error}"
    },
    profiles: {
      invalidName: "El nombre del perfil debe ser un único nombre de archivo, sin separadores de ruta y de como máximo 250 bytes",
      notFound: "perfil '{name}' no encontrado",
      writeFailed: "no se pudo escribir el perfil: {error}",
      deleteFailed: "no se pudo eliminar el perfil: {error}"
    },
    templates: {
      writeFailed: "no se pudieron escribir las plantillas: {error}",
      copySaveRunning: "Ya se están guardando plantillas copiadas. Reintenta en breve",
      copySaveStartFailed: "No se pudo iniciar el guardado de plantillas copiadas: {error}",
      copySaveUnconfirmed: "No se confirmó el guardado de plantillas copiadas y aún podría completarse. Revisa las plantillas antes de reintentar",
      reloadUnconfirmed: "Se guardaron las plantillas, pero no se confirmó su recarga. Vuelve a conectarte y revisa la configuración",
      tooManyCopies: "Demasiadas plantillas en la selección copiada",
      duplicateCopyIds: "Los ID de las plantillas copiadas deben ser únicos",
      changedSinceCopy: "La plantilla '{id}' cambió. Vuelve a cargarla y revísala antes de guardar las rutas copiadas."
    },
    catalog: {
      inspectionRunning: "Ya se está revisando el almacenamiento multimedia. Reintenta en breve",
      inventoryIncomplete: "Inventario de almacenamiento multimedia incompleto: {error}",
      inspectionStartFailed: "No se pudo revisar el almacenamiento multimedia: {error}",
      inspectionTimedOut: "La revisión multimedia agotó el tiempo de espera. La limpieza sigue deshabilitada. Comprueba el acceso al almacenamiento y reintenta.",
      idTooLong: "El ID de la plantilla del catálogo supera los 128 bytes",
      stopping: "El daemon se está deteniendo. La instalación del catálogo no está disponible",
      alreadyRunning: "Ya hay una instalación del catálogo en curso. Comprueba su estado antes de reintentar.",
      startFailed: "No se pudo iniciar la instalación del catálogo: {error}",
      workerStopped: "El proceso del catálogo se detuvo inesperadamente. Vuelve a cargar las plantillas antes de reintentar. La publicación podría haberse completado.",
      cancelledShutdown: "Instalación del catálogo cancelada durante el cierre del daemon",
      installFailed: "falló la instalación: {error}",
      cancelledBeforeSave: "Instalación del catálogo cancelada antes de guardar durante el cierre del daemon",
      saveUnconfirmed: "No se pudo confirmar el guardado de la plantilla: {error}. Se conservaron los recursos verificados porque la publicación podría haberse completado. Vuelve a cargar las plantillas antes de reintentar.",
      reloadNotConfirmed: "La plantilla se guardó, pero el daemon se detuvo antes de recargarla. Vuelve a conectarte y revisa las plantillas antes de reintentar."
    },
    backups: {
      alreadyRunning: "Ya hay una operación de copia de seguridad en curso. Reintenta en breve.",
      reloadNotConfirmed: "La copia de seguridad se restauró en disco, pero el daemon se detuvo antes de recargarla. Vuelve a conectarte y revisa la configuración",
      workerStartFailed: "No se pudo iniciar el proceso de copia de seguridad: {error}",
      unconfirmed: "La operación de copia de seguridad no terminó en tres segundos y aún podría completarse. Comprueba el almacenamiento de estado y vuelve a conectarte para revisar la configuración antes de reintentar"
    },
    installation: {
      setupInProgress: "La configuración del entorno de ejecución sigue en curso. Vuelve a comprobar en breve",
      checkRunning: "Ya hay una comprobación de instalación en ejecución. Vuelve a comprobar en breve"
    },
    recovery: {
      noStartupBlock: "Este LCD no tiene un bloqueo de recuperación de inicio. Actualiza su estado",
      clearNotAccepted: "El daemon se detuvo antes de aceptar el desbloqueo de recuperación",
      noFailedMedia: "No hay contenido con errores para reintentar. Actualiza su estado",
      mediaRetryQueued: "Ya hay un reintento de contenido en cola",
      mediaRetryNotAccepted: "El daemon se detuvo antes de aceptar el reintento de contenido",
      openRgbNotFailed: "OpenRGB no está activado con un error. Actualiza su estado",
      openRgbRetryQueued: "Ya hay un reintento de OpenRGB en cola",
      openRgbRetryNotAccepted: "El daemon se detuvo antes de aceptar el reintento de OpenRGB"
    },
    lcd: {
      startupUploadBusy: "Espera a que termine la carga de la imagen de inicio antes de cambiar el estado del LCD",
      brightnessOutOfRange: "El brillo del LCD debe estar entre 0 y 100",
      brightnessRequestIdTooLong: "El ID de la solicitud de brillo del LCD es demasiado largo",
      brightnessUnconfirmed: "No se confirmó la aplicación del brillo del LCD: {error}"
    },
    startupImage: {
      unsupported: "El dispositivo conectado no admite cargar una imagen de inicio",
      tooLarge: "La imagen de inicio supera el límite de datos del dispositivo",
      invalidJpeg: "JPEG de inicio no válido o demasiado grande",
      alreadyRunning: "Aún hay otra carga de imagen de inicio en curso",
      notQueued: "El daemon se detuvo; la imagen de inicio no se puso en cola",
      jobNotCurrent: "La tarea de imagen de inicio ya no es la actual"
    },
    desktop: {
      notFailed: "La pantalla de escritorio seleccionada ya no está en estado de error. Actualiza su estado.",
      retryNotQueued: "El daemon se está deteniendo. El reintento no se puso en cola"
    },
    displayMode: {
      pidUnavailable: "PID de producto del dispositivo no disponible",
      notQueued: "El daemon se está deteniendo. El cambio de modo no se puso en cola",
      unsupported: "el dispositivo no admite cambiar el modo de pantalla"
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
      sensorFailed: "Falló la vista previa de sensor: {error}"
    },
    pixelClean: {
      requestExpired: "La solicitud de limpieza de píxeles caducó",
      startTimeout: "se agotó el tiempo de espera al iniciar la limpieza de píxeles: {error}",
      stopTimeout: "se agotó el tiempo de espera al detener la limpieza de píxeles: {error}",
      sessionIdRequired: "se requiere session_id",
      preparationExpired: "Preparación de limpieza de píxeles desconocida o caducada",
      groupRecoveryRunning: "La recuperación del grupo LCD sigue en curso",
      startupUploadRunning: "La carga de la imagen de inicio sigue en curso",
      mediaPreparationBusy: "Espera a que termine la preparación del contenido LCD antes de iniciar la limpieza de píxeles",
      preparationPending: "Hay otra preparación de limpieza de píxeles pendiente",
      targetsBusy: "Las pantallas LCD de destino están ocupadas. Reintenta en breve.",
      lcdNotInitialized: "La inicialización del LCD no ha terminado. Revisa el Estado de la instalación antes de iniciar la limpieza de píxeles.",
      tooManyConcurrent: "Se pueden limpiar como máximo 16 LCD a la vez",
      noMatchingTargets: "Ningún LCD activo coincide con la solicitud",
      tooManyTargets: "La limpieza de píxeles admite como máximo 16 destinos por solicitud",
      sessionIdFailed: "Al crear el ID de sesión de limpieza de píxeles: {error}",
      preparationStartFailed: "Al iniciar la preparación de limpieza de píxeles: {error}",
      unknownPreparation: "Preparación de limpieza de píxeles desconocida",
      notReady: "La limpieza de píxeles no está lista",
      lcdDisconnected: "El LCD se desconectó durante la preparación. Se conservó la sesión anterior.",
      lcdChanged: "El LCD cambió durante la preparación. Se conservó la sesión anterior."
    },
    wireless: {
      queueFull: "la cola de operaciones inalámbricas está llena",
      idsExhausted: "se agotaron los ID de operaciones inalámbricas",
      operationNotFound: "operación inalámbrica no encontrada o caducada",
      invalidMac: "dirección MAC inalámbrica no válida",
      invalidDeviceId: "formato de device_id no válido",
      queueDisconnected: "la cola de comandos inalámbricos está desconectada",
      noDevice: "no se encontró ningún dispositivo inalámbrico"
    }
  },
  status: {
    media: {
      preparationStopped: "La preparación del contenido se detuvo sin producir un resultado. Guarda de nuevo para reintentar.",
      initializationFailed: "Falló la inicialización del LCD: {error}. Reinicia el daemon para reintentar la inicialización.",
      attachmentFailed: "No se pudo asociar el contenido: {error}",
      h264Unavailable: "H.264 no disponible. Se usa JPEG: {error}",
      jpegTransferFailed: "Falló la transferencia JPEG: {error}",
      h264FileTransferFailed: "Falló la transferencia del archivo H.264: {error}",
      liveH264TransferFailed: "Falló la transferencia H.264 en vivo: {error}",
      h264PlaybackFailed: "Falló la reproducción H.264. Revisa los registros del daemon y luego usa Reintentar contenido con errores en Estado de la instalación.",
      jpegRenderingFailed: "Falló el renderizado JPEG. Revisa los registros del daemon y luego usa Reintentar contenido con errores en Estado de la instalación.",
      frameTransferFailed: "Falló la transferencia de fotogramas LCD: {error}",
      recoveryGaveUp: "La recuperación automática del LCD se detuvo tras {attempts} intentos. Usa Reintentar contenido con errores en Estado de la instalación. {error}",
      transferInterrupted: "Se interrumpió la transferencia de paquetes LCD",
      usbTransferFailed: "Falló la transferencia USB después de tres intentos: {error}",
      playbackFailed: "Falló la reproducción de contenido: {error}"
    },
    brightness: {
      initializationFailed: "Falló la inicialización del LCD: {error}",
      writeFailed: "No se pudo escribir el brillo del LCD: {error}",
      lcdRemoved: "Se retiró el LCD antes de aplicar el brillo"
    },
    startupImage: {
      recovery: "La reproducción se pausó tras una carga interrumpida. Borra la recuperación en Estado de la instalación o reinicia el daemon. Apaga y enciende la pantalla si sigue sin responder.",
      failedWithRecovery: "{error}. La reproducción se pausó tras una carga interrumpida. Borra la recuperación en Estado de la instalación o reinicia el daemon. Apaga y enciende la pantalla si sigue sin responder.",
      workerFailed: "Falló el proceso de carga de inicio. La reproducción se pausó tras una carga interrumpida. Borra la recuperación en Estado de la instalación o reinicia el daemon. Apaga y enciende la pantalla si sigue sin responder.",
      busy: "Hay otra operación LCD en curso",
      stopPixelCleaning: "Detén la limpieza de píxeles antes de cargar una imagen de inicio",
      waitForMedia: "Espera a que termine la preparación del contenido LCD",
      targetsBusy: "Las pantallas LCD de destino están ocupadas",
      configureLiveImage: "Configura una imagen en vivo para este LCD en la configuración de LCD antes de cargar su imagen de inicio",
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
      h2IdentityPending: "La correspondencia de identidad USB e inalámbrica de H2 aún no está disponible. Espera a recibir telemetría del dispositivo y reintenta",
      h2IdentityDuplicate: "Varias pantallas USB informan la misma identidad inalámbrica H2"
    },
    backups: {
      notRegularFile: "La copia de seguridad no es un archivo normal",
      mustBeRegularFile: "La copia de seguridad debe ser un archivo normal, no un enlace simbólico ni un archivo especial",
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
      tooManyProfiles: "Demasiados archivos de respaldo de perfiles"
    },
    config: {
      tooLarge: "La configuración supera los 16 MiB",
      duplicateLcdSerial: "Se quitó la entrada LCD duplicada del número de serie '{serial}'",
      duplicateLcdSerialKeptPrefixed: "Se quitó la entrada LCD duplicada del número de serie '{serial}' (se conservó la forma con prefijo hid:)",
      lcdEntryMissingIdentity: "A la entrada LCD le faltan 'index' y 'serial'",
      duplicateLcdEntry: "Entrada LCD duplicada '{identifier}'"
    },
    catalog: {
      legacyDirectory: "Directorio de catálogo antiguo o instalado manualmente. La limpieza automática no está disponible porque no tiene un comprobante de propiedad compatible. Las plantillas existentes pueden seguir usando estos archivos.",
      selectDirectory: "Selecciona un único nombre de directorio multimedia",
      reviewRunning: "Ya hay una revisión de contenido en curso. Espera antes de revisar otro directorio",
      reviewWorkerStopped: "El proceso de revisión de contenido se detuvo inesperadamente",
      reviewStartFailed: "No se pudo iniciar la revisión del contenido: {error}",
      reviewReplaced: "La revisión del contenido fue reemplazada o el daemon se reinició. Vuelve a revisar el directorio",
      assetsReferenced: "Hay referencias a los recursos multimedia. Consérvalos y vuelve a revisarlos después de quitar las referencias",
      reviewMissing: "La revisión del contenido está en curso, fue reemplazada o no existe. Vuelve a revisar",
      reviewAgain: "Vuelve a revisar los archivos multimedia antes de eliminarlos",
      removalWorkerStopped: "El proceso de eliminación multimedia se detuvo inesperadamente. Revisa los archivos restantes",
      removalStartFailed: "No se pudo iniciar la eliminación multimedia: {error}"
    },
    openRgb: {
      portInUse: "El puerto {port} ya está en uso",
      bindFailed: "No se pudo abrir el puerto {port}: {error}",
      stopped: "OpenRGB se detuvo. Revisa los registros del daemon y luego reintenta OpenRGB."
    },
    desktop: {
      workerExited: "El proceso de escritorio terminó sin informar un resultado",
      setupFailed: "Falló la configuración del escritorio: {reason}"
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
      checkTimedOut: "La comprobación de acceso multimedia no terminó. El almacenamiento podría no estar disponible. Repáralo y vuelve a comprobar."
    },
    pixelClean: {
      preparationCancelled: "Preparación cancelada",
      budgetExceeded: "La preparación de la limpieza de píxeles supera el límite de 64 MiB",
      preparationPanicked: "El proceso de preparación de limpieza de píxeles sufrió un fallo interno",
      preparingFailed: "Al preparar {device}: {error}"
    }
  },
  devices: {
    wireless: {
      imageUploadRunning: "Espera a que termine la carga inalámbrica de imagen antes de cambiar la vinculación",
      bindingPending: "hay otra operación de vinculación inalámbrica pendiente",
      deviceOffline: "el dispositivo no está conectado",
      boundToOnlineController: "el dispositivo {mac} está vinculado a otro controlador que está en línea",
      deviceLimit: "se pueden vincular como máximo 10 dispositivos inalámbricos",
      strimerLimit: "se pueden vincular como máximo 3 dispositivos Strimer",
      lcdCLimit: "solo se puede vincular un HydroShift II LCD-C",
      lcdSLimit: "solo se puede vincular un HydroShift II LCD-S",
      ownedByOnlineController: "el dispositivo {mac} pertenece a otro controlador que está en línea",
      rxNotConnected: "RX no conectado",
      stopping: "el controlador inalámbrico se está deteniendo",
      notDiscovered: "no se encontró el dispositivo durante la búsqueda",
      noFreeRxSlot: "no hay ranuras RX libres: todas las de este adaptador están en uso"
    },
    rgb: {
      ringRecoveryPending: "La conexión LCD no se ha recuperado de una carga RGB. Las siguientes cargas están en espera.",
      softwareCoolingActive: "Los cambios RGB esperan mientras el control por software de ventiladores o bomba usa este dispositivo."
    },
    zone: {
      ring: "Anillo",
      caseRing: "Anillo del gabinete",
      screenRing: "Anillo de la pantalla",
      ledStrip: "Tira LED",
      pumpHead: "Cabezal de la bomba",
      fans: "Ventiladores",
      fan: "Ventilador {number}",
      port: "Puerto {number}",
      sync: "Sincronización"
    },
    edgeHub: {
      gpu2Connector: "Conector GPU 2",
      gpu1Connector: "Conector GPU 1",
      hubAmbient: "Ambiente del concentrador",
      stale: "Las lecturas de temperatura están desactualizadas",
      waiting: "Esperando lecturas de temperatura",
      waitingAfterResume: "Esperando una lectura nueva tras reanudar"
    }
  },
  control: {
    serviceAction: {
      checkingState: "Comprobando el estado del servicio…",
      checking: "Comprobando el estado del servicio y la propiedad del hardware…",
      authorize: "Aprueba la solicitud de autorización del servicio para continuar…",
      waiting: "Esperando al servicio y verificando la propiedad del hardware…",
      started: "Servicio iniciado. Se verificaron la identidad del daemon y la configuración cargada.",
      stopped: "Servicio detenido correctamente. Se liberó la propiedad del hardware.",
      restarted: "Servicio reiniciado. Se verificaron la nueva identidad del daemon y la configuración cargada.",
      unverified: "No se pudo verificar la finalización del servicio: {detail}. No se forzó su terminación ni se reintentó automáticamente. Vuelve a comprobar los servicios y revisa el journal del servicio seleccionado.",
      interrupted: "Se interrumpió la verificación del servicio. Vuelve a comprobar los servicios antes de reintentar.",
      alreadyRunning: "Hay otra operación de servicio en curso",
      dispatchFailed: "No se reintentó la acción. Vuelve a comprobar el estado del servicio si la solicitud agotó el tiempo de espera: {error}"
    },
    switch: {
      checkingPrerequisites: "Comprobando requisitos para cambiar de servicio…",
      checking: "Comprobando ambas cuentas de servicio, la selección de inicio y la configuración guardada…",
      oldMediaUnavailable: "El contenido anterior del destino no está disponible. Se hará una copia de seguridad de su configuración y se reemplazará por la configuración copiada.",
      preparing: "Preparando la configuración y decodificando el contenido copiado con la cuenta de destino…",
      stoppingSource: "Pausando los inicios en conflicto y deteniendo correctamente el daemon actual…",
      publishing: "Publicando la configuración y el contenido preparados con respaldos de recuperación…",
      starting: "Iniciando y verificando el daemon seleccionado…",
      switched: "Modo de servicio cambiado. Se verificaron la cuenta seleccionada y la configuración cargada.",
      restoring: "Restaurando el modo de servicio anterior…",
      nothingToRecover: "No hay ningún cambio de servicio que recuperar.",
      archived: "Se archivó el registro del cambio completado.",
      restored: "Modo de servicio anterior restaurado y verificado.",
      interrupted: "Se interrumpió el cambio de servicio. Usa Recuperar cambio antes de probar otro modo.",
      failed: "Falló el cambio de servicio. Vuelve a comprobar el Estado de la instalación. Si hay una recuperación pendiente, elige Recuperar cambio. Revisa el journal de lianli-control-switch.service o lianli-control-recovery.service.",
      alreadyRunning: "Hay otro cambio de servicio en curso",
      actionRunning: "Hay otra acción de servicio en curso"
    },
    route: {
      unsupportedContainer: "El acceso a los servicios del anfitrión no está disponible en este contenedor",
      hostSpawnMissing: "Ejecuta distrobox-host-exec true de forma interactiva dentro de este contenedor para instalar host-spawn y luego vuelve a comprobar. Esta comprobación no instala ningún auxiliar.",
      busHidden: "El bus de sesión del usuario anfitrión no es visible en este contenedor: {error}",
      busForeign: "El bus de sesión visible del anfitrión no pertenece a este usuario",
      hostToolMissing: "No está disponible /usr/bin/{name} en el anfitrión. No se pueden comprobar los servicios de forma segura",
      bridgeFailed: "Falló el puente de comandos del anfitrión: {error}. Verifica el auxiliar de sesión de Flatpak del anfitrión y el acceso del contenedor al bus de sesión del anfitrión.",
      ownershipLockUnavailable: "El bloqueo de propiedad del anfitrión no está disponible",
      operationLockUnavailable: "El bloqueo de operaciones de servicio del anfitrión no está disponible",
      startupPaused: "El inicio del daemon está pausado por un cambio de servicio sin terminar. Recupéralo antes de iniciar cualquiera de los modos",
      ownerChanged: "El propietario del hardware cambió durante la revisión del proceso. Vuelve a comprobar los servicios"
    },
    mediaImport: {
      identityMismatch: "El auxiliar de importación devolvió una identidad distinta. Revisa el almacenamiento antes de reintentar",
      workerStopped: "El proceso de importación se detuvo. Es posible que se hayan copiado archivos. Revisa el almacenamiento antes de reintentar."
    },
    mediaStorage: {
      noReceipt: "Sin comprobante de propiedad. Se conserva como almacenamiento sin verificar",
      unpublishedReceipt: "El comprobante de propiedad no tiene un directorio publicado. Puede haber una importación pendiente o interrumpida. Revisa los metadatos y las referencias antes de eliminar.",
      invalidReceipt: "Comprobante de propiedad conservado no válido: {error}",
      interruptedRemoval: "Eliminación interrumpida. Revisa los archivos restantes y las referencias antes de reanudar"
    }
  },
  gui: {
    compatibility: {
      versionMismatch: "Los cambios están deshabilitados: la interfaz/cliente {client} y el daemon {daemon} deben tener versiones coincidentes. Actualiza ambos y reinicia correctamente el daemon seleccionado.",
      noChecks: "Los cambios están deshabilitados: este daemon no tiene comprobaciones de compatibilidad. Actualiza ambas aplicaciones y reinicia correctamente el daemon seleccionado.",
      unreported: "Los cambios están deshabilitados: este daemon no puede informar su compatibilidad. Actualiza ambas aplicaciones y reinicia correctamente el daemon seleccionado."
    },
    ipc: {
      connectFailed: "no se puede conectar con el daemon en {path}: {error}",
      responseFailed: "Falló la respuesta del daemon. No se reintentó la solicitud porque puede haberse aplicado: {error}",
      noCandidates: "no hay sockets candidatos del daemon",
      guardSupplied: "El backend de la interfaz proporciona las comprobaciones de compatibilidad",
      compatibilityUnverified: "No se puede verificar la compatibilidad del daemon: {error}",
      daemonChanged: "El daemon cambió. Revisa la configuración copiada antes de guardar",
      unsupportedRequest: "Solicitud no compatible: {error}",
      serviceBusy: "Espera a que termine la operación de servicio antes de cambiar la configuración del daemon."
    },
    service: {
      progressDisappeared: "El progreso del servicio desapareció. Vuelve a comprobar los servicios reales antes de reintentar.",
      progressUnreadable: "No se puede leer el progreso del servicio: {error}",
      closeEditor: "Guarda y cierra el editor de plantillas antes de administrar los servicios.",
      busy: "Hay otra acción de servicio en curso.",
      observeFailed: "No se puede consultar el progreso del servicio: {error}",
      replaced: "Otra operación reemplazó este registro de progreso. Vuelve a comprobar los servicios reales.",
      observeSwitchFailed: "No se puede consultar el progreso del cambio: {error}",
      switchProgressDisappeared: "El progreso del cambio desapareció. Vuelve a comprobar antes de reintentar.",
      switchReplaced: "Otro cambio reemplazó el registro de progreso. Vuelve a comprobar los servicios reales.",
      hostSupportInstalled: "Integración con el anfitrión instalada. Elige el modo de servicio que quieres iniciar.",
      submissionInterrupted: "Se interrumpió el envío desde la interfaz. Vuelve a comprobar el progreso independiente del servicio antes de reintentar.",
      editorBlocked: "Espera a que termine la operación de servicio antes de abrir el editor de plantillas."
    },
    installation: {
      cacheUnavailable: "La caché de instalación no está disponible",
      alreadyRunning: "Ya hay una comprobación de instalación en curso. Vuelve a intentarlo en breve."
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
      mainWindow: "Exporta e importa curvas de ventilador desde la ventana principal"
    },
    diagnostics: {
      previewMainWindow: "Abre la exportación de diagnóstico desde la ventana principal",
      saveMainWindow: "Guarda las exportaciones de diagnóstico desde la ventana principal",
      logsMainWindow: "Elige los registros del daemon desde la ventana principal",
      previewRunning: "Aún se está generando otra vista previa de diagnóstico",
      selectDaemonLogs: "Selecciona registros del daemon. Los del proceso de sesión por sí solos no bastan",
      previewTimedOut: "La vista previa de diagnóstico agotó el tiempo de espera. Repara el acceso al journal y vuelve a intentarlo: {error}",
      previewChanged: "La vista previa cambió. Genérala y revísala de nuevo antes de guardar",
      logsRequired: "Se requieren registros del daemon. Restablece el acceso al journal y genera otra vista previa antes de guardar"
    },
    managedImport: {
      daemonChanged: "El daemon conectado cambió. Revisa la selección antes de copiar",
      submissionPending: "Ya hay un envío de importación pendiente",
      serviceBusy: "Espera a que termine la operación de servicio antes de importar contenido",
      updateDaemon: "Actualiza el daemon antes de copiar los recursos de plantillas personalizadas",
      unknownMode: "El modo del daemon es desconocido. Vuelve a conectarte antes de importar",
      noResult: "No hay ningún resultado de importación registrado",
      replaced: "Esta importación está activa o fue reemplazada. Vuelve a comprobar el progreso",
      unverified: "La importación no tiene un resultado verificado"
    },
    mediaPreview: {
      relativePath: "La vista previa necesita una ruta absoluta al contenido",
      unsupportedType: "Este tipo de archivo no se puede previsualizar",
      openFailed: "No se puede abrir el contenido: {error}",
      inspectFailed: "No se puede revisar el contenido: {error}",
      notFile: "La vista previa necesita un archivo normal",
      tooLarge: "El archivo es demasiado grande para previsualizarlo",
      readFailed: "No se puede leer el contenido: {error}"
    },
    startupImage: {
      unsupportedExtension: "Elige una imagen estática PNG, JPEG o BMP",
      openFailed: "Al abrir la imagen de inicio: {error}",
      notFile: "Elige un archivo de imagen normal",
      tooLarge: "La imagen supera los 8 MiB",
      emptyOrTooLarge: "Elige una imagen que no esté vacía y ocupe menos de 8 MiB",
      notImage: "El archivo seleccionado no es una imagen PNG, JPEG o BMP"
    },
    externalLink: {
      httpsOnly: "Solo se pueden abrir enlaces https",
      hostSpawnMissing: "host-spawn no está instalado en este contenedor. Ejecuta distrobox-host-exec true una vez dentro del contenedor y vuelve a intentarlo",
      startFailed: "No se puede iniciar xdg-open: {error}",
      launcherFailed: "xdg-open falló ({status})",
      checkFailed: "No se puede comprobar xdg-open: {error}",
      portalFailed: "El portal de escritorio falló ({portal}); {error}"
    }
  }
} satisfies typeof en;
