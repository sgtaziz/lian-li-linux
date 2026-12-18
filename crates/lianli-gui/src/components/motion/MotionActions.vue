<script setup lang="ts">
import { watch } from "vue";
import { useMessage } from "naive-ui";
import { backendText } from "@/utils/backendText";
import { useRoute } from "vue-router";
import { useTranslate } from "@/i18n";
import { useMotionStore } from "@/stores/motion";

const route = useRoute();
const motion = useMotionStore();
const t = useTranslate();
const message = useMessage();

watch(() => motion.error, failure => {
  if (failure && route.name !== "motion") message.error(failure);
}, { flush: "sync" });

watch(() => motion.status?.last_error, failure => {
  if (failure && route.name !== "motion") {
    message.error(backendText(failure, motion.status?.last_error_ui));
  }
}, { flush: "sync" });
</script>

<template>
  <n-button v-if="motion.status?.sequence && route.name !== 'motion'" size="small"
    type="warning" secondary :disabled="motion.pending || motion.status.sequence.cancel_requested"
    @click="motion.execute('cancel', motion.origin)">
    {{ t(motion.status.sequence.cancel_requested ? "motion.cancelling" : "motion.cancel") }}
  </n-button>
  <n-button v-if="motion.armed" size="small" type="warning" secondary @click="motion.disarm()">
    {{ t("motion.disarm") }}
  </n-button>
</template>
