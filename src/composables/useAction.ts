import { computed, ref } from 'vue';
import { useI18n } from '@/i18n';
import { errorCode } from '@/services/libraryApi';

/** Runs one operation at a time, and keeps the message of the last failure. */
export function useAction() {
  const { t } = useI18n();
  const busy = ref(false);
  const code = ref<string | null>(null);

  const message = computed(() => {
    const errors: Record<string, string> = t.value.errors;
    return code.value && (errors[code.value] ?? errors.internal);
  });

  /** Tells whether the operation succeeded. */
  async function run(action: () => Promise<unknown>): Promise<boolean> {
    if (busy.value) {
      return false;
    }
    busy.value = true;
    code.value = null;
    try {
      await action();
      return true;
    } catch (error) {
      code.value = errorCode(error);
      return false;
    } finally {
      busy.value = false;
    }
  }

  return { busy, code, message, run };
}
