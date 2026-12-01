@row_set n=1 row=contract/wrapper-channel-methods/hook-event cell=promise seen=2 detector=none
value: Hook to wrapper: a request answered null after the append for Spine and SessionEnd hooks, an id-less notification for Activity hooks; a SessionStart may carry the optional transcript param beside the event, which the wrapper re-checks for a session-start line only and drops otherwise.
basis: fct-yjl7rxi4
because: A Spine or SessionEnd hook now sends hook.event as a request answered null after the wrapper's append, so the row calling every hook.event a notification is false.
@row_set n=2 row=contract/hook-decision-detail/channel-unreachable cell=promise seen=1 detector=none
value: hook fails open with this detail when the channel cannot be reached, a replayed or absent snapshot included, or when a hook.event reply is a fault, of another shape, or fails to read after the frame.
basis: fct-yjl7rxi4
because: channel-unreachable is now also written for a fault reply, a reply of another shape or a failed read after the hook.event frame, so the row's cause list is incomplete.
@row_add n=1 row=contract/hook-decision-detail/deadline area=error-handling fact=F1 detector=none
boundary: hook-decision detail
item: deadline
promise: hook fails open with this detail when a dialog's reply, or a Spine or SessionEnd hook's hook.event request, gets no reply by its deadline; a SessionEnd hook so failed makes no direct append.
basis: fct-yjl7rxi4
because: The deadline detail, the dialog tier's until now, is also written by a Spine or SessionEnd hook whose hook.event request goes unanswered by its 750 ms deadline, and no row states it.
@row_add n=2 row=decision/session-end-direct-append-only-unsent area=error-handling fact=F2 detector=none
name: SessionEnd direct append only for an unsent frame
rule: A SessionEnd hook appends directly only when its hook.event frame was never sent; once the frame is sent, no direct append is made whatever the outcome.
basis: fct-yjl7rxi4
because: The direct append is now limited to a frame never sent, so a SessionEnd whose request went out and failed is not appended twice, which no row says.
@row_add n=3 row=decision/hook-event-request-behind-ipc-controls area=threat-model-summary fact=F3 detector=D-security-input
name: hook.event request form mapped to the IPC controls
rule: The request form of hook.event, sent by Spine and SessionEnd hooks and answered null after the wrapper's append, sits behind the same IPC controls as the notification: server verified before the frame, peer euid, frame cap and wrapper re-validation.
except: Activity hooks keep the id-less notification, which the server still accepts.
basis: fct-yjl7rxi4
because: The chunk adds a request form of hook.event on the wrapper channel, and a new channel method form needs its entry mapping it to the IPC controls.
@row_add n=4 row=decision/hook-wait-by-closed-tier area=input-validation fact=F4 detector=D-security-input
name: Hook wait chosen by the closed hook tier
rule: Which hooks wait for the wrapper's append of hook.event is read from the agent contract's closed hook-tier enum alone: Spine and SessionEnd wait, Activity does not, with no second list of event words.
why: The CLI does not await the Activity tier, so a wait there buys no order and adds a way to fail open under load.
state: provisional
basis: fct-i2i7f7t3
because: The chunk splits hook delivery by tier, read only from the contract's closed enum on a delegate's technical word, and no row states that choice.
