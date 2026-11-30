@row_add n=1 row=decision/gated-reading-against-the-product-build area=e2e-test-strategy fact=F1 detector=none
name: Gated live reading taken against the product build
rule: A gated live reading of real behaviour is read against the product build the operator runs, named by its own path, never against whatever viola the PATH resolves.
why: On the host the PATH can resolve to a pinned older copy, so a PATH lookup would read another build than the one under test.
state: provisional
basis: fct-srlxkdma, fct-cvpjsoda
because: The R4b reading had to be of the product's own run while the plan's entry named a PATH lookup that resolved to a pinned older copy, so the relays named the product's path and test-plan holds no row binding later gated readings to it.
@row_none n=1 fact=F2 type=4
relied: viola up's unnamed re-open takes a shutdown's session-end as an end to re-open and leaves out an instance whose log shows a child-exited.
