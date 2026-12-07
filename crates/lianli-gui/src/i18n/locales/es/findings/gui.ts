import type en from "../../en/findings/gui";

const messages: typeof en = {
  hostUnavailable: {
    title: "La integración con el anfitrión no está disponible",
    remediation:
      "Usa una instalación nativa o restaura la integración /run/host de Distrobox. El daemon no puede iniciarse de forma segura con un bloqueo privado del contenedor.",
  },
  desktopStartupFound: {
    title: "Se encontraron los archivos empaquetados de inicio de sesión del escritorio",
    remediation:
      "Revisa lianli-session.service o sigue la guía de inicio de escritorio para compilaciones desde código fuente. Este auxiliar solo es necesario para el modo escritorio.",
  },
  desktopStartupMissing: {
    title: "No está configurado el inicio automático con la sesión de escritorio",
    remediation:
      "Revisa lianli-session.service o sigue la guía de inicio de escritorio para compilaciones desde código fuente. Este auxiliar solo es necesario para el modo escritorio.",
  },
  usbRules: {
    title: "Reglas empaquetadas de permisos USB",
    remediation:
      "Instala las reglas USB actuales en el anfitrión, recarga las reglas udev y vuelve a aplicarlas. Revisa las reglas personalizadas intencionales antes de reemplazarlas. Comprobar archivos no basta para verificar permisos de dispositivos.",
  },
  usbRulesCustomAccess: {
    title: "Reglas empaquetadas de permisos USB",
    remediation:
      "No se requiere reemplazar las reglas. Conserva las reglas personalizadas que funcionan. Revisa los errores de apertura en los registros del daemon y vuelve a comprobar después de cambiar la configuración.",
  },
  hardwareOwnerUnreachable: {
    title: "No se puede contactar al propietario del hardware",
    remediation:
      "Espera a que termine el inicio o el cambio de servicio y vuelve a comprobar. Si persiste, revisa los registros del daemon y la visibilidad del socket. Para un daemon en Distrobox, inicia la interfaz en el mismo contenedor o expón el socket de ejecución del anfitrión.",
  },
  daemonConnectionUnavailable: {
    title: "Conexión con el daemon no disponible",
    remediation:
      "Elige un servicio en Configuración o inicia tu daemon manualmente y vuelve a comprobar. En Distrobox, la interfaz y el daemon deben compartir un socket de ejecución visible.",
  },
  runtimeChecksUnavailable: {
    title: "Comprobaciones de instalación en ejecución no disponibles",
    remediation:
      "Instala la versión correspondiente de lianli-control junto a la interfaz y el daemon, inicia el servicio seleccionado y vuelve a comprobar. Consulta la guía de solución de problemas para compilaciones desde código fuente y diagnóstico sin conexión.",
  },
  daemonLockIdentity: {
    title: "Identidad del bloqueo del daemon conectado",
    remediation:
      "Actualiza todas las vías de inicio del daemon, detén correctamente al propietario anterior y reinicia el servicio seleccionado. No elimines un archivo de bloqueo activo ni inicies otro daemon para repararlo.",
  },
  ownershipLock: {
    title: "Bloqueo de propiedad compartido del daemon",
    remediation:
      "Instala la regla tmpfiles proporcionada en el anfitrión y ejecuta sudo systemd-tmpfiles --create lianli.conf. Nunca elimines ni reemplaces un bloqueo mientras el daemon esté en ejecución.",
  },
};

export default messages;
