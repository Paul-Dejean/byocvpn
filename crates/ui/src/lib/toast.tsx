import { toast } from "react-hot-toast";
import { ToastCard } from "../components/common/ToastCard";
import { ToastTone } from "../types/toast";

export function showWarningToast(message: string) {
  toast.custom((currentToast) => (
    <ToastCard
      tone={ToastTone.WARNING}
      isVisible={currentToast.visible}
      onDismiss={() => toast.dismiss(currentToast.id)}
    >
      {message}
    </ToastCard>
  ));
}
