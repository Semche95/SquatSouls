<script setup>
import { computed } from 'vue';
import { t } from '../i18n/i18n.js';
import { useSessionLimit } from '../composables/useSessionLimit.js';
import { vTooltip } from '../ui/tooltip.js';
import DisabledTip from './DisabledTip.vue';

// Progress of the session towards its limit, next to the jokers; the tooltip says what it counts. A limit in play
// time not reached yet can be paused there by an icon button, and a badge tells while it is paused.
const { limit, playTime, used, max, reached, paused, setPaused } = useSessionLimit();

const tip = computed(() => {
  if (paused.value) return t('play.limitPausedTip');
  if (reached.value) return t('play.sessionLimitTip');
  return t(`play.limitTips.${limit.value.kind}`, { program: t('app.tabs.program') });
});

const toggle = computed(() => (paused.value ? t('play.resumeLimit') : t('play.pauseLimit')));

const text = computed(() =>
  limit.value.kind === 'exercises'
    ? t('play.limitExercises', { used: used.value, n: max.value }, max.value)
    : t('play.limitTime', { used: Math.floor(used.value / 60), max: limit.value.value }),
);
</script>

<template>
  <span v-if="limit" class="limit-bar">
    <DisabledTip :tip="tip">
      <span class="session-limit" :class="{ full: reached || paused }">
        {{ text }}
        <span class="gauge"><span :style="{ width: `${Math.min(100, (100 * used) / max)}%` }"></span></span>
      </span>
    </DisabledTip>
    <span v-if="paused" class="limit-paused">{{ t('play.limitPaused') }}</span>
    <button
      v-if="playTime && !reached"
      v-tooltip="{ content: toggle, placement: 'top' }"
      type="button"
      class="ghost limit-pause"
      :aria-label="toggle"
      @click="setPaused(!paused)"
    >
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
        <path v-if="paused" d="M8 5l11 7-11 7Z" />
        <path v-else d="M9 5v14M15 5v14" stroke-width="2.4" />
      </svg>
    </button>
  </span>
</template>
