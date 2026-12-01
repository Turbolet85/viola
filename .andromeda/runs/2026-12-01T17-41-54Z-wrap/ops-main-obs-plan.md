@row_set n=1 row=contract/dialog-spans/span-chain cell=promise seen=1 detector=none
value: hook.handle › channel.request(hook.dialog) → channel.dispatch › run.dialog_register › run.dialog_await; the decision is the hook-decision line inside hook.handle, not a span; driver side answer.client › channel.request(answer) → channel.dispatch.
basis: fct-vegii25s
because: The standing promise puts channel.request on a thread of its own, false since request_until carries the span on the calling thread; the shorter promise drops the thread claim and adds nothing.
