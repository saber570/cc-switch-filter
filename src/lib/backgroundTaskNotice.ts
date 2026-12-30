import i18n from "@/i18n";
import { toast } from "@/lib/toast";
import { usageApi } from "@/lib/api/usage";
import { queryClient } from "@/lib/query";
import { MODELS_DEV_SYNC_CONFIG_QUERY_KEY } from "@/lib/modelsDevAutoSync";
import {
  DEFAULT_MODEL_CATALOG_SOURCE,
  type ModelCatalogSource,
} from "@/types/usage";
import { extractErrorMessage } from "@/utils/errorUtils";

/** Report failed catalog sync once per launch without blocking startup. */
export type BackgroundTask = "modelsDevSync";
const shownThisLaunch = new Set<BackgroundTask>();
const MAX_DETAIL_LENGTH = 300;

const NETWORK_FAILURE =
  /error sending request|connect|tunnel|dns error|timed out|timeout/i;

function detailOf(error: unknown): string {
  const text = (extractErrorMessage(error) || String(error)).trim();
  if (NETWORK_FAILURE.test(text)) {
    return i18n.t("backgroundTask.networkError");
  }
  return text.length > MAX_DETAIL_LENGTH
    ? `${text.slice(0, MAX_DETAIL_LENGTH)}…`
    : text;
}

async function disableModelsDevAutoSync() {
  try {
    const state = await usageApi.getModelsDevSyncConfig();
    await usageApi.saveModelsDevSyncConfig({
      ...state.config,
      autoSyncEnabled: false,
    });
    await queryClient.invalidateQueries({
      queryKey: MODELS_DEV_SYNC_CONFIG_QUERY_KEY,
    });
    toast.success(i18n.t("backgroundTask.modelsDevSyncDisabled"), {
      duration: 6000,
    });
  } catch (error) {
    toast.error(
      i18n.t("backgroundTask.disableFailed", { error: detailOf(error) }),
    );
  }
}

export function notifyBackgroundTaskFailed(
  task: BackgroundTask,
  error: unknown,
  options?: { source?: ModelCatalogSource },
) {
  if (shownThisLaunch.has(task)) return;
  shownThisLaunch.add(task);

  const detail = detailOf(error);
  const source = options?.source ?? DEFAULT_MODEL_CATALOG_SOURCE;
  // 启动时可能正盖着别的对话框，给足时间看清楚、点按钮
  const common = { duration: 20000, closeButton: true } as const;

  toast.warning(i18n.t("backgroundTask.modelsDevSyncFailed.title"), {
    ...common,
    description: i18n.t("backgroundTask.modelsDevSyncFailed.description", {
      source,
      detail,
    }),
    action: {
      label: i18n.t("backgroundTask.disableModelsDevSync"),
      onClick: () => void disableModelsDevAutoSync(),
    },
  });
}
