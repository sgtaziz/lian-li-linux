import type en from "../en/findings";

export default {
  feature: {
    configuredLcdMedia: "Contenido LCD configurado",
    daemonConnection: "Conexión con el daemon",
    daemonOwnership: "Propiedad del daemon",
    daemonStartup: "Inicio del daemon",
    desktopDisplayLoginStartup: "Inicio de captura de escritorio al iniciar sesión",
    deviceInitialization: "Inicialización de dispositivos",
    evdiDesktopMode: "Modo escritorio EVDI",
    fanAndPumpControl: "Control de ventiladores y bomba",
    hermesDesktopCapture: "Captura de escritorio Hermes",
    installation: "Instalación",
    installationChecks: "Comprobaciones de instalación",
    lcdInitialization: "Inicialización del LCD",
    mediaPreparation: "Preparación de contenido",
    openrgbSdkServer: "Servidor SDK de OpenRGB",
    optionalDesktopBackend: "Backend de escritorio opcional",
    processCredentials: "Credenciales del proceso",
    runtimeInstallationChecks: "Comprobaciones de instalación en ejecución",
    savedConfiguration: "Configuración guardada",
    serviceManagement: "Administración de servicios",
    serviceStartup: "Inicio de servicios",
    serviceSwitching: "Cambio de servicios",
    services: "Servicios",
    settingsPersistence: "Persistencia de la configuración",
    usbAccess: "Acceso USB",
    wirelessControl: "Control inalámbrico"
  },
  contextPattern: {
    desktopUser: "Usuario de escritorio: {context}",
    daemonUid: "UID {uid} del daemon: {context}",
    hostAccountUid: "Cuenta {uid} del anfitrión",
    nativeProcessUid: "UID {uid} del proceso nativo",
    distroboxProcessUid: "Distrobox {name}, UID {uid} del proceso",
    unsupportedContainerUid: "Contenedor no compatible, UID {uid}",
    distrobox: "Distrobox {name}",
    processUid: "UID {uid} del proceso",
    effectiveUidBackend: "UID efectivo {uid}, backend HID {backend}"
  },
  context: {
    containerHostUnavailable: "Contenedor. Anfitrión no disponible",
    daemonLastLoadAttempt: "Último intento de carga del daemon",
    desktopUser: "Usuario de escritorio",
    guiConnection: "Conexión de la interfaz",
    host: "Anfitrión",
    hostAccount: "Cuenta del anfitrión",
    hostKernel: "Kernel del anfitrión",
    hostUserServiceCaptureInDistrobox: "Servicio de usuario del anfitrión. Captura dentro de Distrobox",
    hostViaContainerBridge: "Anfitrión mediante puente del contenedor",
    hostViaDistrobox: "Anfitrión mediante Distrobox",
    nativeDaemon: "Daemon nativo",
    selectedDaemon: "Daemon seleccionado",
    unsupportedContainer: "Contenedor no compatible"
  },
  control: {
    lingeringGuidance: {
      title: "Inicio de sistema en Distrobox",
      remediation: "En el anfitrión, ejecuta sudo loginctl enable-linger {uid} y vuelve a comprobar. Esto permite que los servicios de usuario de esta cuenta se ejecuten antes de iniciar sesión y después de cerrarla. Lian Li Linux no lo cambia automáticamente."
    },
    lingeringAccountUnknown: {
      title: "Inicio de sistema en Distrobox",
      remediation: "Verifica la cuenta de la unidad de sistema del anfitrión y sigue la guía de persistencia de servicios de usuario de Distrobox."
    },
    mediaTool: {
      title: "Disponibilidad de {tool}",
      remediation: "Instala FFmpeg con ffprobe y libx264 en el entorno del daemon (dentro de su Distrobox, si corresponde). Verifica el PATH del servicio, vuelve a comprobar y guarda los ajustes del contenido con errores para reintentar. No se requiere un codificador de GPU."
    },
    moduleUnavailable: {
      title: "Módulo de pantalla opcional: {module}",
      remediation: "Comprueba la instalación del anfitrión con la guía de backends de escritorio. Hyprland no necesita un módulo de pantalla opcional."
    },
    moduleLoaded: {
      title: "Módulo de pantalla opcional: {module}"
    },
    moduleLoadFailed: {
      title: "Módulo de pantalla opcional: {module}",
      remediation: "Revisa el registro del kernel del anfitrión y repara la compatibilidad o firma del módulo. Reintenta el modo escritorio después de repararlo."
    },
    moduleBuildFilesMissing: {
      title: "Módulo de pantalla opcional: {module}",
      remediation: "Faltan los archivos de compilación correspondientes al kernel del anfitrión. Instala el paquete de desarrollo del kernel y repara la compilación DKMS según las instrucciones del paquete del anfitrión."
    },
    moduleBuildIncomplete: {
      title: "Módulo de pantalla opcional: {module}",
      remediation: "Revisa el registro de compilación DKMS del anfitrión y termina de instalar el módulo para el kernel en ejecución."
    },
    moduleInstalled: {
      title: "Módulo de pantalla opcional: {module}",
      remediation: "Si necesitas este backend, sigue las instrucciones de inicio del controlador del anfitrión."
    },
    moduleNotInstalled: {
      title: "Módulo de pantalla opcional: {module}",
      remediation: "Instala este controlador en el anfitrión solo si necesitas su backend de escritorio. Hyprland utiliza una salida virtual nativa."
    },
    lockAccess: {
      title: "Acceso del proceso al bloqueo de propiedad del anfitrión",
      remediation: "Instala la regla tmpfiles del anfitrión proporcionada y ejecuta sudo systemd-tmpfiles --create lianli.conf. Para configurar el servicio de usuario, agrega tu usuario al grupo lianli del anfitrión, cierra y vuelve a iniciar sesión y reinicia el servicio seleccionado. Un servicio de sistema debe usar la cuenta y el grupo lianli empaquetados. No reemplaces un bloqueo activo."
    },
    lockAccessDistrobox: {
      title: "Acceso del proceso al bloqueo de propiedad del anfitrión",
      remediation: "Aplica la configuración de tmpfiles y grupos del anfitrión, cierra y vuelve a iniciar sesión; luego detén el contenedor existente, vuelve a entrar y reinicia su servicio de usuario. Compara los ID numéricos de grupo visibles en el contenedor. Que los nombres coincidan no basta. No crees un bloqueo privado ni instales las reglas del anfitrión solo dentro del contenedor."
    },
    groupCredentials: {
      title: "Credenciales numéricas de grupo",
      remediation: "Instala la regla tmpfiles del anfitrión proporcionada y ejecuta sudo systemd-tmpfiles --create lianli.conf. Para configurar el servicio de usuario, agrega tu usuario al grupo lianli del anfitrión, cierra y vuelve a iniciar sesión y reinicia el servicio seleccionado. Un servicio de sistema debe usar la cuenta y el grupo lianli empaquetados. No reemplaces un bloqueo activo."
    },
    groupCredentialsDistrobox: {
      title: "Credenciales numéricas de grupo",
      remediation: "Aplica la configuración de tmpfiles y grupos del anfitrión, cierra y vuelve a iniciar sesión; luego detén el contenedor existente, vuelve a entrar y reinicia su servicio de usuario. Compara los ID numéricos de grupo visibles en el contenedor. Que los nombres coincidan no basta. No crees un bloqueo privado ni instales las reglas del anfitrión solo dentro del contenedor."
    },
    groupMembershipStale: {
      title: "La pertenencia a grupos cambió después de iniciar este proceso",
      remediation: "Instala la regla tmpfiles del anfitrión proporcionada y ejecuta sudo systemd-tmpfiles --create lianli.conf. Para configurar el servicio de usuario, agrega tu usuario al grupo lianli del anfitrión, cierra y vuelve a iniciar sesión y reinicia el servicio seleccionado. Un servicio de sistema debe usar la cuenta y el grupo lianli empaquetados. No reemplaces un bloqueo activo."
    },
    groupMembershipStaleDistrobox: {
      title: "La pertenencia a grupos cambió después de iniciar este proceso",
      remediation: "Aplica la configuración de tmpfiles y grupos del anfitrión, cierra y vuelve a iniciar sesión; luego detén el contenedor existente, vuelve a entrar y reinicia su servicio de usuario. Compara los ID numéricos de grupo visibles en el contenedor. Que los nombres coincidan no basta. No crees un bloqueo privado ni instales las reglas del anfitrión solo dentro del contenedor."
    },
    groupMissing: {
      title: "Al proceso le falta el grupo numérico del bloqueo del anfitrión",
      remediation: "Instala la regla tmpfiles del anfitrión proporcionada y ejecuta sudo systemd-tmpfiles --create lianli.conf. Para configurar el servicio de usuario, agrega tu usuario al grupo lianli del anfitrión, cierra y vuelve a iniciar sesión y reinicia el servicio seleccionado. Un servicio de sistema debe usar la cuenta y el grupo lianli empaquetados. No reemplaces un bloqueo activo."
    },
    groupMissingDistrobox: {
      title: "Al proceso le falta el grupo numérico del bloqueo del anfitrión",
      remediation: "Aplica la configuración de tmpfiles y grupos del anfitrión, cierra y vuelve a iniciar sesión; luego detén el contenedor existente, vuelve a entrar y reinicia su servicio de usuario. Compara los ID numéricos de grupo visibles en el contenedor. Que los nombres coincidan no basta. No crees un bloqueo privado ni instales las reglas del anfitrión solo dentro del contenedor."
    },
    evdiLibraryLoaded: {
      title: "Biblioteca EVDI de espacio de usuario"
    },
    evdiLibraryMissing: {
      title: "Biblioteca EVDI de espacio de usuario",
      remediation: "Instala libevdi 1.14 o 1.15 donde se ejecuta el daemon: lian-li-linux-evdi en Fedora, libevdi0 en Debian o Ubuntu, o evdi-dkms en Arch. Luego reinicia el servicio del daemon."
    },
    evdiLibraryMissingDistrobox: {
      title: "Biblioteca EVDI de espacio de usuario",
      remediation: "Instala la biblioteca dentro del contenedor con distrobox-enter --name {name} -- sudo dnf install --setopt=install_weak_deps=False lian-li-linux-evdi, o libevdi0 en un contenedor Debian o Ubuntu, y reinicia el servicio del daemon. La biblioteca del anfitrión no es visible en el contenedor."
    },
    hermesAccessGranted: {
      title: "Acceso de renderizado Hermes del anfitrión"
    },
    hermesAccess: {
      title: "Acceso de renderizado Hermes del anfitrión",
      remediation: "Instala las reglas 60-lianli.rules actuales en el anfitrión, ejecuta sudo udevadm control --reload-rules y reinicia la PC. Incluyen la corrección de ACL de Hermes del anfitrión. Instalarlas solo en Distrobox no basta. Si el acceso sigue fallando, consulta la sección de permisos de Hermes de la guía de configuración."
    },
    loginStartupUnavailable: {
      title: "No se pudo revisar el inicio de sesión del escritorio",
      remediation: "Dentro del contenedor '{name}', ejecuta: lianli-control distrobox-service-unit --desktop-session --box '{name}'. Revisa la salida e instálala como ~/.config/systemd/user/lianli-session.service en el anfitrión. En el anfitrión ejecuta systemctl --user daemon-reload y luego systemctl --user enable --now lianli-session.service. Mantén compartidas con el contenedor las vistas de procesos y del entorno de ejecución privado de usuario del anfitrión. Consulta la guía de Distrobox para rutas personalizadas. Este auxiliar de captura no inicia el daemon de hardware. Revisa los registros del anfitrión con journalctl --user -u lianli-session.service -b -n 100 --no-pager. Esta comprobación no inicia ni cambia servicios."
    },
    loginStartupNotInstalled: {
      title: "El servicio opcional de inicio de sesión del escritorio no está instalado",
      remediation: "Dentro del contenedor '{name}', ejecuta: lianli-control distrobox-service-unit --desktop-session --box '{name}'. Revisa la salida e instálala como ~/.config/systemd/user/lianli-session.service en el anfitrión. En el anfitrión ejecuta systemctl --user daemon-reload y luego systemctl --user enable --now lianli-session.service. Mantén compartidas con el contenedor las vistas de procesos y del entorno de ejecución privado de usuario del anfitrión. Consulta la guía de Distrobox para rutas personalizadas. Este auxiliar de captura no inicia el daemon de hardware. Revisa los registros del anfitrión con journalctl --user -u lianli-session.service -b -n 100 --no-pager. Esta comprobación no inicia ni cambia servicios."
    },
    loginStartupDisabled: {
      title: "El inicio opcional con la sesión de escritorio está desactivado",
      remediation: "Dentro del contenedor '{name}', ejecuta: lianli-control distrobox-service-unit --desktop-session --box '{name}'. Revisa la salida e instálala como ~/.config/systemd/user/lianli-session.service en el anfitrión. En el anfitrión ejecuta systemctl --user daemon-reload y luego systemctl --user enable --now lianli-session.service. Mantén compartidas con el contenedor las vistas de procesos y del entorno de ejecución privado de usuario del anfitrión. Consulta la guía de Distrobox para rutas personalizadas. Este auxiliar de captura no inicia el daemon de hardware. Revisa los registros del anfitrión con journalctl --user -u lianli-session.service -b -n 100 --no-pager. Esta comprobación no inicia ni cambia servicios."
    },
    loginStartupMissing: {
      title: "El servicio de inicio de sesión del escritorio no existe o no está disponible",
      remediation: "Dentro del contenedor '{name}', ejecuta: lianli-control distrobox-service-unit --desktop-session --box '{name}'. Revisa la salida e instálala como ~/.config/systemd/user/lianli-session.service en el anfitrión. En el anfitrión ejecuta systemctl --user daemon-reload y luego systemctl --user enable --now lianli-session.service. Mantén compartidas con el contenedor las vistas de procesos y del entorno de ejecución privado de usuario del anfitrión. Consulta la guía de Distrobox para rutas personalizadas. Este auxiliar de captura no inicia el daemon de hardware. Revisa los registros del anfitrión con journalctl --user -u lianli-session.service -b -n 100 --no-pager. Esta comprobación no inicia ni cambia servicios."
    },
    loginStartupOutdatedRecipe: {
      title: "El servicio de inicio de sesión del escritorio necesita la definición actual",
      remediation: "Dentro del contenedor '{name}', ejecuta: lianli-control distrobox-service-unit --desktop-session --box '{name}'. Revisa la salida e instálala como ~/.config/systemd/user/lianli-session.service en el anfitrión. En el anfitrión ejecuta systemctl --user daemon-reload y luego systemctl --user enable --now lianli-session.service. Mantén compartidas con el contenedor las vistas de procesos y del entorno de ejecución privado de usuario del anfitrión. Consulta la guía de Distrobox para rutas personalizadas. Este auxiliar de captura no inicia el daemon de hardware. Revisa los registros del anfitrión con journalctl --user -u lianli-session.service -b -n 100 --no-pager. Esta comprobación no inicia ni cambia servicios."
    },
    loginStartupNotEnabled: {
      title: "El servicio de inicio de sesión del escritorio no está activado de forma persistente",
      remediation: "Dentro del contenedor '{name}', ejecuta: lianli-control distrobox-service-unit --desktop-session --box '{name}'. Revisa la salida e instálala como ~/.config/systemd/user/lianli-session.service en el anfitrión. En el anfitrión ejecuta systemctl --user daemon-reload y luego systemctl --user enable --now lianli-session.service. Mantén compartidas con el contenedor las vistas de procesos y del entorno de ejecución privado de usuario del anfitrión. Consulta la guía de Distrobox para rutas personalizadas. Este auxiliar de captura no inicia el daemon de hardware. Revisa los registros del anfitrión con journalctl --user -u lianli-session.service -b -n 100 --no-pager. Esta comprobación no inicia ni cambia servicios."
    },
    loginStartupFailed: {
      title: "Falló el servicio de inicio de sesión del escritorio",
      remediation: "Dentro del contenedor '{name}', ejecuta: lianli-control distrobox-service-unit --desktop-session --box '{name}'. Revisa la salida e instálala como ~/.config/systemd/user/lianli-session.service en el anfitrión. En el anfitrión ejecuta systemctl --user daemon-reload y luego systemctl --user enable --now lianli-session.service. Mantén compartidas con el contenedor las vistas de procesos y del entorno de ejecución privado de usuario del anfitrión. Consulta la guía de Distrobox para rutas personalizadas. Este auxiliar de captura no inicia el daemon de hardware. Revisa los registros del anfitrión con journalctl --user -u lianli-session.service -b -n 100 --no-pager. Esta comprobación no inicia ni cambia servicios."
    },
    loginStartupConfigured: {
      title: "El inicio con la sesión de escritorio está configurado",
      remediation: "Dentro del contenedor '{name}', ejecuta: lianli-control distrobox-service-unit --desktop-session --box '{name}'. Revisa la salida e instálala como ~/.config/systemd/user/lianli-session.service en el anfitrión. En el anfitrión ejecuta systemctl --user daemon-reload y luego systemctl --user enable --now lianli-session.service. Mantén compartidas con el contenedor las vistas de procesos y del entorno de ejecución privado de usuario del anfitrión. Consulta la guía de Distrobox para rutas personalizadas. Este auxiliar de captura no inicia el daemon de hardware. Revisa los registros del anfitrión con journalctl --user -u lianli-session.service -b -n 100 --no-pager. Esta comprobación no inicia ni cambia servicios."
    },
    loginStartupUnavailableInvalidBox: {
      title: "No se pudo revisar el inicio de sesión del escritorio",
      remediation: "El nombre detectado de Distrobox no es válido. Sigue la guía de inicio de escritorio en Distrobox. Revisa los registros del anfitrión con journalctl --user -u lianli-session.service -b -n 100 --no-pager. Esta comprobación no inicia ni cambia servicios."
    },
    loginStartupNotInstalledInvalidBox: {
      title: "El servicio opcional de inicio de sesión del escritorio no está instalado",
      remediation: "El nombre detectado de Distrobox no es válido. Sigue la guía de inicio de escritorio en Distrobox. Revisa los registros del anfitrión con journalctl --user -u lianli-session.service -b -n 100 --no-pager. Esta comprobación no inicia ni cambia servicios."
    },
    loginStartupDisabledInvalidBox: {
      title: "El inicio opcional con la sesión de escritorio está desactivado",
      remediation: "El nombre detectado de Distrobox no es válido. Sigue la guía de inicio de escritorio en Distrobox. Revisa los registros del anfitrión con journalctl --user -u lianli-session.service -b -n 100 --no-pager. Esta comprobación no inicia ni cambia servicios."
    },
    loginStartupMissingInvalidBox: {
      title: "El servicio de inicio de sesión del escritorio no existe o no está disponible",
      remediation: "El nombre detectado de Distrobox no es válido. Sigue la guía de inicio de escritorio en Distrobox. Revisa los registros del anfitrión con journalctl --user -u lianli-session.service -b -n 100 --no-pager. Esta comprobación no inicia ni cambia servicios."
    },
    loginStartupOutdatedRecipeInvalidBox: {
      title: "El servicio de inicio de sesión del escritorio necesita la definición actual",
      remediation: "El nombre detectado de Distrobox no es válido. Sigue la guía de inicio de escritorio en Distrobox. Revisa los registros del anfitrión con journalctl --user -u lianli-session.service -b -n 100 --no-pager. Esta comprobación no inicia ni cambia servicios."
    },
    loginStartupNotEnabledInvalidBox: {
      title: "El servicio de inicio de sesión del escritorio no está activado de forma persistente",
      remediation: "El nombre detectado de Distrobox no es válido. Sigue la guía de inicio de escritorio en Distrobox. Revisa los registros del anfitrión con journalctl --user -u lianli-session.service -b -n 100 --no-pager. Esta comprobación no inicia ni cambia servicios."
    },
    loginStartupFailedInvalidBox: {
      title: "Falló el servicio de inicio de sesión del escritorio",
      remediation: "El nombre detectado de Distrobox no es válido. Sigue la guía de inicio de escritorio en Distrobox. Revisa los registros del anfitrión con journalctl --user -u lianli-session.service -b -n 100 --no-pager. Esta comprobación no inicia ni cambia servicios."
    },
    loginStartupConfiguredInvalidBox: {
      title: "El inicio con la sesión de escritorio está configurado",
      remediation: "El nombre detectado de Distrobox no es válido. Sigue la guía de inicio de escritorio en Distrobox. Revisa los registros del anfitrión con journalctl --user -u lianli-session.service -b -n 100 --no-pager. Esta comprobación no inicia ni cambia servicios."
    },
    switchPrerequisites: {
      title: "El cambio de servicios necesita integración con el anfitrión",
      remediation: "Instala las versiones correspondientes del auxiliar de control del anfitrión, systemd-run y Polkit. En Distrobox, usa Configurar integración con el anfitrión en Configuración. Ejecuta un agente de autenticación del escritorio y vuelve a comprobar."
    },
    serviceSelection: {
      title: "La selección de servicio del anfitrión no está verificada",
      remediation: "Resuelve cualquier cambio de servicio sin terminar antes de iniciar un daemon. Si los registros de selección no son válidos o están ocultos, sigue la guía de modos de servicio y conserva los archivos de recuperación. No crees un archivo de selección privado en el contenedor."
    },
    distroboxRecipe: {
      title: "Los controles de servicio de Distrobox necesitan la definición actual del servicio",
      remediation: "Dentro del contenedor '{name}', ejecuta: lianli-control distrobox-service-unit --box '{name}'. Se muestra la unidad de usuario del anfitrión sin instalarla ni iniciarla. Para rutas personalizadas, pasa --distrobox-enter con la ruta del ejecutable del anfitrión y --binaries con el directorio de ejecutables del contenedor. Revisa la salida, detén correctamente cualquier daemon anterior e instálala como ~/.config/systemd/user/lianli-daemon.service en el anfitrión; allí ejecuta systemctl --user daemon-reload. Sigue la guía de Distrobox antes de activarla."
    },
    distroboxRecipeInvalidBox: {
      title: "Los controles de servicio de Distrobox necesitan la definición actual del servicio",
      remediation: "El nombre detectado de Distrobox no es válido. Sigue la guía de Distrobox para seleccionar un contenedor existente y actualizar la unidad de usuario del anfitrión."
    },
    distroboxRecipeUnsupported: {
      title: "Los controles de servicio de Distrobox necesitan la definición actual del servicio",
      remediation: "Sigue la guía de Distrobox para actualizar la unidad de usuario del anfitrión y recargar el administrador de servicios de usuario. Mantén ambos ejecutables de la aplicación instalados en el mismo contenedor. Detén correctamente cualquier daemon anterior antes de cambiar su unidad."
    },
    operationLock: {
      title: "Los controles de servicio necesitan la configuración actual del anfitrión",
      remediation: "Instala el archivo packaging/tmpfiles.d/lianli.conf actual en el anfitrión, ejecuta sudo systemd-tmpfiles --create lianli.conf y vuelve a comprobar."
    },
    ownershipKernel: {
      title: "La propiedad del bloqueo del kernel no está verificada",
      remediation: "Restaura el bloqueo compartido y el puente del anfitrión antes de cambiar de modo. Un PID escrito en el archivo no demuestra la propiedad actual."
    },
    ownershipProcess: {
      title: "El servicio del propietario del hardware no está verificado",
      remediation: "Vuelve a comprobar después de que termine el inicio o cierre. Para cambiar de servicio se necesita acceso a los procesos del anfitrión y al cgroup del servicio. No detengas un PID basándote solo en su número."
    },
    userService: {
      title: "Servicio de hardware de usuario",
      remediation: "Comprueba la configuración y el journal de los servicios del anfitrión. Instala las unidades proporcionadas y selecciona un modo de hardware. No inicies otro daemon mientras haya un propietario en ejecución."
    },
    systemService: {
      title: "Servicio de hardware de sistema",
      remediation: "Comprueba la configuración y el journal de los servicios del anfitrión. Instala las unidades proporcionadas y selecciona un modo de hardware. No inicies otro daemon mientras haya un propietario en ejecución."
    },
    globalUserUnverified: {
      title: "El inicio global de usuario no está verificado",
      remediation: "Comprueba la activación global de servicios de usuario en el anfitrión antes de seleccionar el modo sistema."
    },
    serviceConflict: {
      title: "Selecciones de servicios de hardware en conflicto",
      remediation: "Elige un único modo de servicio de hardware. Resuelve la activación global de usuario y los propietarios iniciados manualmente antes de cambiar. No detengas el daemon de otro usuario."
    },
    globalUserEnabled: {
      title: "Servicio de hardware activado para todos los usuarios",
      remediation: "Pide al administrador que desactive la opción global predeterminada y seleccione el inicio solo para el usuario previsto o para el servicio de sistema."
    },
    mediaTempStorage: {
      title: "Almacenamiento multimedia temporal",
      remediation: "Comprueba el acceso al directorio de la cuenta del daemon, el estado del montaje, el espacio libre y las cuotas en su espacio de nombres de archivos. Si falta el directorio de estado, créalo con el propietario previsto para el daemon siguiendo la guía de instalación. Repara el almacenamiento, vuelve a comprobar y reintenta el guardado o la preparación de contenido que falló."
    },
    stateStorage: {
      title: "Almacenamiento del directorio de estado",
      remediation: "Comprueba el acceso al directorio de la cuenta del daemon, el estado del montaje, el espacio libre y las cuotas en su espacio de nombres de archivos. Si falta el directorio de estado, créalo con el propietario previsto para el daemon siguiendo la guía de instalación. Repara el almacenamiento, vuelve a comprobar y reintenta el guardado o la preparación de contenido que falló."
    },
    usbNodeAccess: {
      title: "Permisos de nodos USB/HID",
      remediation: "Aplica las reglas USB y los cambios de grupo del anfitrión y reinicia la sesión o el servicio. En Distrobox, detén el contenedor y vuelve a entrar. Si faltan nodos hidraw, repara el kernel o la visibilidad de dispositivos. Revisa los errores de apertura en los registros del daemon."
    }
  },
  daemon: {
    wiredIdentitySave: {
      title: "No se pudo guardar la migración de identidad por cable",
      remediation: "Repara la configuración o restaura un respaldo; luego guarda o reinicia el servicio. Volver a comprobar muestra el resultado de la última carga."
    },
    wiredIdentity: {
      title: "La configuración del dispositivo por cable requiere atención",
      remediation: "Repara la configuración o restaura un respaldo; luego guarda o reinicia el servicio. Volver a comprobar muestra el resultado de la última carga."
    },
    configurationLoad: {
      title: "Carga de configuración",
      remediation: "Repara la configuración o restaura un respaldo; luego guarda o reinicia el servicio. Volver a comprobar muestra el resultado de la última carga."
    },
    templateLoad: {
      title: "Carga de plantillas personalizadas",
      remediation: "Repara la configuración o restaura un respaldo; luego guarda o reinicia el servicio. Volver a comprobar muestra el resultado de la última carga."
    },
    wirelessInitialization: {
      title: "Falló la inicialización inalámbrica",
      remediation: "Comprueba las conexiones del transmisor y receptor, los registros del daemon y los permisos USB. Los ventiladores y las bombas inalámbricos mantienen su última velocidad hasta recuperar el enlace. El daemon reintenta y restablece automáticamente los adaptadores que no responden. Volver a comprobar solo lee el estado."
    },
    wirelessTransmitterUnresponsive: {
      title: "El transmisor inalámbrico dejó de responder",
      remediation: "Desconecta el transmisor inalámbrico y vuelve a conectarlo. Los intentos de reiniciarlo por software fallaron. Los ventiladores y las bombas inalámbricos mantienen su última velocidad hasta que el transmisor vuelva a responder."
    },
    wirelessReceiverUnresponsive: {
      title: "El receptor inalámbrico dejó de responder",
      remediation: "Desconecta el receptor inalámbrico y vuelve a conectarlo. Los intentos de reiniciarlo por software fallaron. Los ventiladores y las bombas inalámbricos mantienen su última velocidad hasta que el receptor vuelva a responder."
    },
    deviceOpenFailed: {
      title: "No se pudo abrir el dispositivo",
      remediation: "Comprueba la conexión, los permisos USB y los registros del daemon. Después de repararlos, reconecta el dispositivo o reinicia su servicio si los reintentos se detuvieron. Volver a comprobar solo lee el estado."
    },
    deviceOpenMore: {
      title: "Otros errores de apertura de dispositivos",
      remediation: "Revisa los registros del daemon para ver los errores restantes."
    },
    lcdInitializationFailed: {
      title: "Falló la inicialización del LCD",
      remediation: "Comprueba el acceso USB y los registros del daemon. Reconecta el LCD o reinicia el servicio después de repararlos. Volver a comprobar solo lee el estado."
    },
    lcdInitializationMore: {
      title: "Otros errores de inicialización de LCD",
      remediation: "Revisa los registros del daemon para ver los errores restantes."
    },
    coolingFallback: {
      title: "Modo de refrigeración de respaldo activo",
      remediation: "Comprueba las fuentes de temperatura en Ventiladores y AIO y vuelve a comprobar."
    },
    coolingTemperatures: {
      title: "Temperaturas de refrigeración"
    },
    openrgbServer: {
      title: "Servidor OpenRGB",
      remediation: "Libera el puerto TCP configurado o corrige el acceso en el espacio de nombres de red del daemon. Usa Reintentar OpenRGB en Configuración para reintentar con los ajustes guardados, o edita el puerto y guarda. Volver a comprobar solo lee el estado."
    },
    runtimeHelperUnavailable: {
      title: "Auxiliar de ejecución no disponible",
      remediation: "Instala o recompila la versión correspondiente de lianli-control junto al daemon. Repara el almacenamiento o los servicios de cuenta no disponibles y vuelve a comprobar."
    }
  },
  gui: {
    hostUnavailable: {
      title: "La integración con el anfitrión no está disponible",
      remediation: "Usa una instalación nativa o restaura la integración /run/host de Distrobox. El daemon no puede iniciarse de forma segura con un bloqueo privado del contenedor."
    },
    desktopStartupFound: {
      title: "Se encontraron los archivos empaquetados de inicio de sesión del escritorio",
      remediation: "Revisa lianli-session.service o sigue la guía de inicio de escritorio para compilaciones desde código fuente. Este auxiliar solo es necesario para el modo escritorio."
    },
    desktopStartupMissing: {
      title: "No está configurado el inicio automático con la sesión de escritorio",
      remediation: "Revisa lianli-session.service o sigue la guía de inicio de escritorio para compilaciones desde código fuente. Este auxiliar solo es necesario para el modo escritorio."
    },
    usbRules: {
      title: "Reglas empaquetadas de permisos USB",
      remediation: "Instala las reglas USB actuales en el anfitrión, recarga las reglas udev y vuelve a aplicarlas. Revisa las reglas personalizadas intencionales antes de reemplazarlas. Comprobar archivos no basta para verificar permisos de dispositivos."
    },
    usbRulesCustomAccess: {
      title: "Reglas empaquetadas de permisos USB",
      remediation: "No se requiere reemplazar las reglas. Conserva las reglas personalizadas que funcionan. Revisa los errores de apertura en los registros del daemon y vuelve a comprobar después de cambiar la configuración."
    },
    hardwareOwnerUnreachable: {
      title: "No se puede contactar al propietario del hardware",
      remediation: "Espera a que termine el inicio o el cambio de servicio y vuelve a comprobar. Si persiste, revisa los registros del daemon y la visibilidad del socket. Para un daemon en Distrobox, inicia la interfaz en el mismo contenedor o expón el socket de ejecución del anfitrión."
    },
    daemonConnectionUnavailable: {
      title: "Conexión con el daemon no disponible",
      remediation: "Elige un servicio en Configuración o inicia tu daemon manualmente y vuelve a comprobar. En Distrobox, la interfaz y el daemon deben compartir un socket de ejecución visible."
    },
    runtimeChecksUnavailable: {
      title: "Comprobaciones de instalación en ejecución no disponibles",
      remediation: "Instala la versión correspondiente de lianli-control junto a la interfaz y el daemon, inicia el servicio seleccionado y vuelve a comprobar. Consulta la guía de solución de problemas para compilaciones desde código fuente y diagnóstico sin conexión."
    },
    daemonLockIdentity: {
      title: "Identidad del bloqueo del daemon conectado",
      remediation: "Actualiza todas las vías de inicio del daemon, detén correctamente al propietario anterior y reinicia el servicio seleccionado. No elimines un archivo de bloqueo activo ni inicies otro daemon para repararlo."
    },
    ownershipLock: {
      title: "Bloqueo de propiedad compartido del daemon",
      remediation: "Instala la regla tmpfiles proporcionada en el anfitrión y ejecuta sudo systemd-tmpfiles --create lianli.conf. Nunca elimines ni reemplaces un bloqueo mientras el daemon esté en ejecución."
    }
  }
} satisfies typeof en;
