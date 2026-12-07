import type en from "../../en/backend/devices";

const messages: typeof en = {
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
    noFreeRxSlot: "no hay ranuras RX libres: todas las de este adaptador están en uso",
  },
  rgb: {
    ringRecoveryPending: "La conexión LCD no se ha recuperado de una carga RGB. Las siguientes cargas están en espera.",
    softwareCoolingActive:
      "Los cambios RGB esperan mientras el control por software de ventiladores o bomba usa este dispositivo.",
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
    sync: "Sincronización",
  },
  edgeHub: {
    gpu2Connector: "Conector GPU 2",
    gpu1Connector: "Conector GPU 1",
    hubAmbient: "Ambiente del concentrador",
    stale: "Las lecturas de temperatura están desactualizadas",
    waiting: "Esperando lecturas de temperatura",
    waitingAfterResume: "Esperando una lectura nueva tras reanudar",
  },
};

export default messages;
