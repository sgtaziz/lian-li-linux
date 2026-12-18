import { watch } from "vue";
import { createRouter, createWebHashHistory, type RouteRecordRaw } from "vue-router";
import { useDaemonStore } from "@/stores/daemon";

async function requireMotionDevice() {
  const daemon = useDaemonStore();
  if (!daemon.ready) {
    await new Promise<void>(resolve => watch(() => daemon.ready, () => resolve(), { once: true }));
  }
  return daemon.motionDevice ? true : { name: "devices", replace: true };
}

const routes: RouteRecordRaw[] = [
  { path: "/", redirect: "/devices" },
  { path: "/devices", name: "devices", component: () => import("@/views/DevicesPage.vue") },
  { path: "/lcd", name: "lcd", component: () => import("@/views/LcdPage.vue") },
  { path: "/motion", name: "motion", beforeEnter: requireMotionDevice, component: () => import("@/views/MotionPage.vue") },
  { path: "/fans", name: "fans", component: () => import("@/views/FansPage.vue") },
  { path: "/rgb", name: "rgb", component: () => import("@/views/RgbPage.vue") },
  { path: "/aio", name: "aio", component: () => import("@/views/AioPage.vue") },
  { path: "/settings", name: "settings", component: () => import("@/views/SettingsPage.vue") },
  { path: "/installation", name: "installation", component: () => import("@/views/InstallationPage.vue") },
  // Secondary windows (rendered without the app shell).
  { path: "/editor", name: "editor", component: () => import("@/views/EditorWindow.vue") },
  { path: "/browser", name: "browser", component: () => import("@/views/BrowserWindow.vue") },
];

export const router = createRouter({
  history: createWebHashHistory(),
  routes,
});

export const MAIN_ROUTES = [
  { name: "devices", labelKey: "nav.devices", icon: "monitor", to: "/devices" },
  { name: "lcd", labelKey: "nav.lcd", icon: "image", to: "/lcd" },
  { name: "motion", labelKey: "motion.title", icon: "motion", to: "/motion" },
  { name: "fans", labelKey: "nav.fans", icon: "fan", to: "/fans" },
  { name: "rgb", labelKey: "nav.rgb", icon: "palette", to: "/rgb" },
  { name: "aio", labelKey: "nav.aio", icon: "droplet", to: "/aio" },
  { name: "settings", labelKey: "nav.settings", icon: "settings", to: "/settings" },
  { name: "installation", labelKey: "nav.installation", icon: "health", to: "/installation" },
] as const;
