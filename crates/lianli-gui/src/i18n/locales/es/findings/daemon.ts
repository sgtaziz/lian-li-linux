import type en from "../../en/findings/daemon";

const messages: typeof en = {
  wiredIdentitySave: {
    title: "No se pudo guardar la migración de identidad por cable",
    remediation:
      "Repara la configuración o restaura un respaldo; luego guarda o reinicia el servicio. Volver a comprobar muestra el resultado de la última carga.",
  },
  wiredIdentity: {
    title: "La configuración del dispositivo por cable requiere atención",
    remediation:
      "Repara la configuración o restaura un respaldo; luego guarda o reinicia el servicio. Volver a comprobar muestra el resultado de la última carga.",
  },
  configurationLoad: {
    title: "Carga de configuración",
    remediation:
      "Repara la configuración o restaura un respaldo; luego guarda o reinicia el servicio. Volver a comprobar muestra el resultado de la última carga.",
  },
  templateLoad: {
    title: "Carga de plantillas personalizadas",
    remediation:
      "Repara la configuración o restaura un respaldo; luego guarda o reinicia el servicio. Volver a comprobar muestra el resultado de la última carga.",
  },
  wirelessInitialization: {
    title: "Falló la inicialización inalámbrica",
    remediation:
      "Comprueba las conexiones del transmisor y receptor, los registros del daemon y los permisos USB. Los ventiladores y las bombas inalámbricos mantienen su última velocidad hasta recuperar el enlace. El daemon reintenta y restablece automáticamente los adaptadores que no responden. Volver a comprobar solo lee el estado.",
  },
  wirelessTransmitterUnresponsive: {
    title: "El transmisor inalámbrico dejó de responder",
    remediation:
      "Desconecta el transmisor inalámbrico y vuelve a conectarlo. Los intentos de reiniciarlo por software fallaron. Los ventiladores y las bombas inalámbricos mantienen su última velocidad hasta que el transmisor vuelva a responder.",
  },
  wirelessReceiverUnresponsive: {
    title: "El receptor inalámbrico dejó de responder",
    remediation:
      "Desconecta el receptor inalámbrico y vuelve a conectarlo. Los intentos de reiniciarlo por software fallaron. Los ventiladores y las bombas inalámbricos mantienen su última velocidad hasta que el receptor vuelva a responder.",
  },
  deviceOpenFailed: {
    title: "No se pudo abrir el dispositivo",
    remediation:
      "Comprueba la conexión, los permisos USB y los registros del daemon. Después de repararlos, reconecta el dispositivo o reinicia su servicio si los reintentos se detuvieron. Volver a comprobar solo lee el estado.",
  },
  deviceOpenMore: {
    title: "Otros errores de apertura de dispositivos",
    remediation: "Revisa los registros del daemon para ver los errores restantes.",
  },
  lcdInitializationFailed: {
    title: "Falló la inicialización del LCD",
    remediation:
      "Comprueba el acceso USB y los registros del daemon. Reconecta el LCD o reinicia el servicio después de repararlos. Volver a comprobar solo lee el estado.",
  },
  lcdInitializationMore: {
    title: "Otros errores de inicialización de LCD",
    remediation: "Revisa los registros del daemon para ver los errores restantes.",
  },
  coolingFallback: {
    title: "Modo de refrigeración de respaldo activo",
    remediation: "Comprueba las fuentes de temperatura en Ventiladores y AIO y vuelve a comprobar.",
  },
  coolingTemperatures: {
    title: "Temperaturas de refrigeración",
  },
  openrgbServer: {
    title: "Servidor OpenRGB",
    remediation:
      "Libera el puerto TCP configurado o corrige el acceso en el espacio de nombres de red del daemon. Usa Reintentar OpenRGB en Configuración para reintentar con los ajustes guardados, o edita el puerto y guarda. Volver a comprobar solo lee el estado.",
  },
  runtimeHelperUnavailable: {
    title: "Auxiliar de ejecución no disponible",
    remediation:
      "Instala o recompila la versión correspondiente de lianli-control junto al daemon. Repara el almacenamiento o los servicios de cuenta no disponibles y vuelve a comprobar.",
  },
};

export default messages;
