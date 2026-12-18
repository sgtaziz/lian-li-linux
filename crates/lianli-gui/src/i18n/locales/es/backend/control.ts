import type en from "../../en/backend/control";

const messages: typeof en = {
  serviceAction: {
    checkingState: "Comprobando el estado del servicio…",
    checking: "Comprobando el estado del servicio y la propiedad del hardware…",
    authorize: "Aprueba la solicitud de autorización del servicio para continuar…",
    waiting: "Esperando al servicio y verificando la propiedad del hardware…",
    started: "Servicio iniciado. Se verificaron la identidad del daemon y la configuración cargada.",
    stopped: "Servicio detenido correctamente. Se liberó la propiedad del hardware.",
    restarted: "Servicio reiniciado. Se verificaron la nueva identidad del daemon y la configuración cargada.",
    unverified:
      "No se pudo verificar la finalización del servicio: {detail}. No se forzó su terminación ni se reintentó automáticamente. Vuelve a comprobar los servicios y revisa el journal del servicio seleccionado.",
    interrupted: "Se interrumpió la verificación del servicio. Vuelve a comprobar los servicios antes de reintentar.",
    alreadyRunning: "Hay otra operación de servicio en curso",
    dispatchFailed:
      "No se reintentó la acción. Vuelve a comprobar el estado del servicio si la solicitud agotó el tiempo de espera: {error}",
    ownerUnverified: "No se pudo verificar el proceso propietario del hardware",
    unownedDaemonAnswers:
      "Un daemon responde por este servicio sin ser propietario del hardware. Espera a que termine de iniciar y vuelve a comprobar los servicios",
  },
  switch: {
    checkingPrerequisites: "Comprobando requisitos para cambiar de servicio…",
    checking: "Comprobando ambas cuentas de servicio, la selección de inicio y la configuración guardada…",
    oldMediaUnavailable:
      "El contenido anterior del destino no está disponible. Se hará una copia de seguridad de su configuración y se reemplazará por la configuración copiada.",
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
    failed:
      "Falló el cambio de servicio. Vuelve a comprobar el Estado de la instalación. Si hay una recuperación pendiente, elige Recuperar cambio. Revisa el journal de lianli-control-switch.service o lianli-control-recovery.service.",
    alreadyRunning: "Hay otro cambio de servicio en curso",
    actionRunning: "Hay otra acción de servicio en curso",
  },
  route: {
    unsupportedContainer: "El acceso a los servicios del anfitrión no está disponible en este contenedor",
    hostSpawnMissing:
      "Ejecuta distrobox-host-exec true de forma interactiva dentro de este contenedor para instalar host-spawn y luego vuelve a comprobar. Esta comprobación no instala ningún auxiliar.",
    busHidden: "El bus de sesión del usuario anfitrión no es visible en este contenedor: {error}",
    busForeign: "El bus de sesión visible del anfitrión no pertenece a este usuario",
    hostToolMissing:
      "No está disponible /usr/bin/{name} en el anfitrión. No se pueden comprobar los servicios de forma segura",
    bridgeFailed:
      "Falló el puente de comandos del anfitrión: {error}. Verifica el auxiliar de sesión de Flatpak del anfitrión y el acceso del contenedor al bus de sesión del anfitrión.",
    ownershipLockUnavailable: "El bloqueo de propiedad del anfitrión no está disponible",
    operationLockUnavailable: "El bloqueo de operaciones de servicio del anfitrión no está disponible",
    startupPaused:
      "El inicio del daemon está pausado por un cambio de servicio sin terminar. Recupéralo antes de iniciar cualquiera de los modos",
    ownerChanged:
      "El propietario del hardware cambió durante la revisión del proceso. Vuelve a comprobar los servicios",
  },
  mediaImport: {
    identityMismatch:
      "El auxiliar de importación devolvió una identidad distinta. Revisa el almacenamiento antes de reintentar",
    workerStopped:
      "El proceso de importación se detuvo. Es posible que se hayan copiado archivos. Revisa el almacenamiento antes de reintentar.",
  },
  mediaStorage: {
    noReceipt: "Sin comprobante de propiedad. Se conserva como almacenamiento sin verificar",
    unpublishedReceipt:
      "El comprobante de propiedad no tiene un directorio publicado. Puede haber una importación pendiente o interrumpida. Revisa los metadatos y las referencias antes de eliminar.",
    invalidReceipt: "Comprobante de propiedad conservado no válido: {error}",
    interruptedRemoval: "Eliminación interrumpida. Revisa los archivos restantes y las referencias antes de reanudar",
  },
};

export default messages;
