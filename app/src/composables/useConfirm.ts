// A press that counts only when repeated, as Delete: the first arms it,
// the second acts. One armed at a time.
import { ref } from "vue";

export function useConfirm(act: (id: number) => void) {
  const armed = ref<number | null>(null);
  function press(id: number) {
    if (armed.value === id) {
      armed.value = null;
      act(id);
    } else {
      armed.value = id;
    }
  }
  return { armed, press };
}
