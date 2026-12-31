"""An independent, synthetic one-row log for host-only mutation tests."""
GRANT = "Metal supervisor grant={} rss=131072 available=11500000000 elapsed_us=123"

ONE_ROW = """
@1
2026-12-30 12:13:14.015 hc-guard[1:2] Metal GPU Validation Enabled
Metal shader_validation=enabled entry=hc_memory_v1 width=64
Metal context=196608 baseline=24543232 recommended=12884901888 max=9534832640 pipeline=18055168 queue=24543232
@2
Metal buffer=root requested=144 allocated=144 reserved=16384
@3
Metal buffer=published requested=72 allocated=72 reserved=16384
@90
Metal phase=upload price=4194304 live=216 delta=0 current=24543232 host_price=16384 staging=24
@4
Metal buffer=index requested=20 allocated=20 reserved=16384
@6
Metal hcvm op=1 rows=1 width=64 owners=1 reads=0 writes=1 guards=10 fault=0
@91
Metal phase=index price=6291456 live=236 delta=0 current=24543232 host_price=0 staging=0
@7
Metal buffer=next requested=72 allocated=72 reserved=16384
@8
Metal buffer=scratch requested=24 allocated=24 reserved=16384
@10
Metal hcvm op=2 rows=1 width=64 owners=1 reads=5 writes=4 guards=18 fault=0
@92
Metal phase=step price=10485760 live=332 delta=0 current=24543232 host_price=0 staging=0
@93
Metal phase=publish price=4194304 live=216 delta=0 current=24543232 host_price=0 staging=0
@94
Metal phase=download price=4194304 live=216 delta=0 current=24543232 host_price=65536 staging=0
Metal released=1 launches=2 after=24543232
@5
Metal device=Apple M1 job=8 rows=1 width=64
"""

LOG = "".join((GRANT.format(line[1:]) if line.startswith("@") else line) + "\n"
              for line in ONE_ROW.strip().splitlines())
