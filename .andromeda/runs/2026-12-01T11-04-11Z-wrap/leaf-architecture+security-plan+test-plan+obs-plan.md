@leaf_group group=architecture+security-plan+test-plan+obs-plan
@leaf_read leaf=.claude/docs/gotchas.md lines=149
last: - For architectural decisions and their rationale, see `doc:
@leaf_read leaf=CLAUDE.md lines=136
last: <!-- USER:session-learnings end -->
@leaf_stands n=1 leaf=.claude/docs/gotchas.md line=124
because: The line sits in an entry retired as history that records a measurement on the retired Windows build, when the SessionEnd hook's hook.event was a notification, and its consequence still holds now, since ctr-wcemv65z takes the direct try-lock append only when the frame was never sent, so a frame that reached the exiting wrapper still skips it.
