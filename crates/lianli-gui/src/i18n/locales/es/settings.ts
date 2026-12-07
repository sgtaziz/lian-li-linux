import type en from "../en/settings";

const messages: typeof en = {
  tray: {
    closeToTray: "Mantener la app en la bandeja al cerrar",
    closeToTrayHint:
      "Al cerrar la ventana, la app se oculta y queda su icono en la bandeja. Usa Salir en el menú de la bandeja para cerrarla por completo. En GNOME, los iconos de bandeja requieren la extensión AppIndicator.",
    unavailable:
      "No hay una bandeja del sistema activa. El panel necesita compatibilidad con StatusNotifierItem, como la que ofrece la extensión AppIndicator en GNOME.",
    icon: "Icono de la bandeja",
    iconHint:
      "Automático sigue el estilo claro u oscuro del escritorio. Elige Claro para un panel oscuro u Oscuro para un panel claro.",
    iconAuto: "Automático",
    iconLight: "Claro",
    iconDark: "Oscuro",
  },
  appearance: {
    title: "Apariencia",
    style: "Estilo",
    styleHint: "La opción Sistema sigue la preferencia de tema claro u oscuro del escritorio.",
    system: "Sistema",
    light: "Claro",
    dark: "Oscuro",
    accent: "Color de acento",
    followDesktop: "Usar el color de acento del escritorio",
    detected: "Detectado en el escritorio: {color}",
    notShared: "El escritorio no comparte un color de acento. Se usará el predeterminado.",
    custom: "Color personalizado",
    useColor: "Usar {color}",
    pickColor: "Elegir cualquier color",
    preview: "Colores generados a partir del color de acento",
    rolePrimary: "Primario",
    rolePrimaryContainer: "Contenedor primario",
    roleSecondary: "Secundario",
    roleTertiary: "Terciario",
    roleSurface: "Superficie",
  },
  configuration: {
    title: "Configuración",
    hidBackend: "Backend HID",
    hidraw: "HIDRAW (recomendado)",
    libusb: "LibUSB (directo)",
    turnOffLcds: "Apagar las pantallas LCD al cerrar el daemon",
    lcdCount: "Cantidad de pantallas LCD",
    fanCurveCount: "Cantidad de curvas de ventilación",
    maxFps: "Límite máximo de FPS",
    hardwareVideo: "Aceleración de video por hardware",
    hardwareVideoHint:
      "Utiliza los codificadores y decodificadores de la GPU disponibles, con alternativa por software. Guarda para aplicarlo a las transmisiones activas.",
    hardwareVideoUpdate: "Actualiza el daemon para administrar el video por hardware desde Configuración.",
  },
  daemon: {
    title: "Estado del daemon",
    connected: "Conectado",
    socket: "Socket",
    version: "Versión del daemon",
    mode: "Modo de configuración",
    file: "Archivo de configuración",
  },
  thermal: {
    title: "Alerta de temperatura",
    active: "Activa",
    monitoring: "Supervisando",
    hint:
      "Cuando la temperatura de la CPU o GPU supera el umbral, todos los dispositivos RGB cambian al color de alerta hasta que la temperatura baje del umbral.",
    enable: "Activar",
    threshold: "Umbral (°C)",
    alertColor: "Color de alerta",
  },
  openrgb: {
    disconnected: "Desconectado",
    running: "En ejecución",
    port: "Puerto {port}",
    starting: "Iniciando…",
    enableServer: "Activar servidor SDK de OpenRGB",
    retry: "Reintentar OpenRGB",
    retryHint: "Se reintentará con el puerto guardado. Guarda para aplicar los cambios.",
    retryQueued:
      "Reintento solicitado con la configuración guardada de OpenRGB. Revisa el estado del servidor para ver el resultado.",
    portLabel: "Puerto",
    authWarning:
      "El servidor del SDK no requiere autenticación, por lo que cualquier proceso local puede controlar la iluminación. Mientras esté activo, se pausan los efectos RGB del servicio.",
  },
  drift: {
    title: "Detección de cambios inesperados en RGB",
    active: "Activa",
    hint:
      "Vuelve a aplicar la configuración RGB guardada si el firmware de un dispositivo inalámbrico restablece su iluminación. Solo para dispositivos inalámbricos.",
    enable: "Activar detección de cambios",
    interval: "Intervalo de comprobación (ms)",
  },
  about: {
    title: "Acerca de",
    tagline: "Alternativa de código abierto a L-Connect 3 para Linux",
    updateCheck: "Buscar actualizaciones",
    updateCheckHint: "Consulta GitHub para buscar versiones nuevas como máximo una vez al día.",
    updateAvailable: "La versión {version} está disponible",
  },
};

export default messages;
