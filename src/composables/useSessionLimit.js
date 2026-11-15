import { computed, onScopeDispose, ref, watch } from 'vue';
import { defineShared } from './shared.js';

// Interval between two readings of the play time, against which a limit in play time applies.
const TICK_MS = 1000;

// Progress of the session towards its limit, as the backend counts it: the exercises asked, the play time without
// the time the app was closed, or the estimated training time. The backend refuses the sets beyond it. The play
// time can be paused, until resumed or until an event is selected.
export const [provideSessionLimit, useSessionLimit] = defineShared(({ session, call }) => {
  const limit = computed(() => session.value.limit ?? null);
  const playTime = computed(() => limit.value?.kind === 'playTime' && !!session.value.startedAt);
  const now = ref(Date.now());
  // Play time counted against the limit, which stops at `limitCountedMax`.
  const played = computed(() => (playTime.value ? Math.min(Math.max(0, Math.floor(now.value / 1000) - session.value.limitCountedFrom), session.value.limitCountedMax) : 0));
  let ticker;
  const stop = () => clearInterval(ticker);
  // Read again whenever the backend counts it from elsewhere, then at each tick until it stops.
  watch(
    [playTime, () => session.value.limitCountedFrom, () => session.value.limitCountedMax],
    ([on]) => {
      stop();
      now.value = Date.now();
      if (on) ticker = setInterval(() => (now.value = Date.now()), TICK_MS);
    },
    { immediate: true },
  );
  watch(
    () => playTime.value && played.value >= session.value.limitCountedMax,
    (stopped) => stopped && stop(),
    { immediate: true },
  );
  onScopeDispose(stop);

  // Exercises asked, or seconds, and the limit in the same unit.
  const used = computed(() => {
    const s = session.value;
    switch (limit.value?.kind) {
      case 'exercises':
        return s.asked;
      case 'playTime':
        return played.value;
      case 'trainingTime':
        return s.askedTime;
      default:
        return 0;
    }
  });
  const max = computed(() => (limit.value?.kind === 'exercises' ? limit.value.value : (limit.value?.value ?? 0) * 60));
  const reached = computed(() => !!limit.value && (used.value >= max.value || (limit.value.kind === 'trainingTime' && session.value.limitFull)));

  const paused = computed(() => playTime.value && session.value.limitPaused);
  async function setPaused(value) {
    try {
      session.value = await call('set_session_limit_paused', { paused: value });
    } catch {
      /* error already shown */
    }
  }

  return { limit, playTime, used, max, reached, paused, setPaused };
});
