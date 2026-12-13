import { resolveValue, toast, Toaster, ToastType } from "react-hot-toast";
import { ToastTone } from "../../types/toast";
import { ToastCard } from "./ToastCard";

const TOAST_DURATION_MILLISECONDS = 4000;

const TONE_BY_TYPE: Record<ToastType, ToastTone> = {
  success: ToastTone.SUCCESS,
  error: ToastTone.DANGER,
  loading: ToastTone.INFO,
  blank: ToastTone.INFO,
  custom: ToastTone.INFO,
};

export function AppToaster() {
  return (
    <Toaster position="bottom-center" toastOptions={{ duration: TOAST_DURATION_MILLISECONDS }}>
      {(currentToast) => (
        <ToastCard
          tone={TONE_BY_TYPE[currentToast.type]}
          isVisible={currentToast.visible}
          onDismiss={() => toast.dismiss(currentToast.id)}
        >
          {resolveValue(currentToast.message, currentToast)}
        </ToastCard>
      )}
    </Toaster>
  );
}
