import * as BackgroundTask from "expo-background-task";
import * as TaskManager from "expo-task-manager";

import { isDatabaseOpen, openEncryptedDatabase, syncNow } from "@/data";

import { capabilityState, type CapabilityState } from "./lifecycle";

const SYNC_TASK = "slatepencil.sync";

/* The OS runs this when it chooses: after a push, on a schedule it sets, or not at all. It uses only
   the encrypted database and the stored session, and it never blocks on the JS bridge staying alive. */
TaskManager.defineTask(SYNC_TASK, async () => {
  try {
    if (!isDatabaseOpen()) await openEncryptedDatabase();
    const result = await syncNow("background");
    return result.blocked || result.offline
      ? BackgroundTask.BackgroundTaskResult.Failed
      : BackgroundTask.BackgroundTaskResult.Success;
  } catch {
    return BackgroundTask.BackgroundTaskResult.Failed;
  }
});

export async function scheduleBackgroundSync(): Promise<CapabilityState> {
  const status = await BackgroundTask.getStatusAsync();
  const restricted = status === BackgroundTask.BackgroundTaskStatus.Restricted;
  if (!restricted) await BackgroundTask.registerTaskAsync(SYNC_TASK, { minimumInterval: 15 });
  return capabilityState({
    supported: true,
    granted: !restricted,
    whenInUseOnly: false,
    taskScheduled: !restricted,
    running: false,
    throttled: false,
    ended: false,
  });
}

export async function cancelBackgroundSync(): Promise<void> {
  if (await TaskManager.isTaskRegisteredAsync(SYNC_TASK))
    await BackgroundTask.unregisterTaskAsync(SYNC_TASK);
}
