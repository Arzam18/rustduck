#!/usr/bin/env python3
# commit-check: owner's yes 29 Dec: one many-core machine as an OpenBench worker with the "rental" account; hard end after MIN minutes, at most $0.60
import queue, concurrent.futures.thread, sys, os, time, json, signal, subprocess
from pathlib import Path
b=os.path.expanduser("~/agent-runs/trial5080/code"); sys.path.insert(0,b)
import trial as T
D=Path("~/agent-runs/cpurent").expanduser(); D.mkdir(exist_ok=True); MID,MIN,THR=int(sys.argv[1]),int(sys.argv[2]),int(sys.argv[3])
api=T.Api(T.KEY.read_text().strip()); say=T.say
o=[x for x in api.call("POST","/v0/bundles/",{"limit":200,"allocated_storage":30,"rentable":{"eq":True},"machine_id":{"eq":MID},"type":"bid"}).get("offers") or []]
o=max(o,key=lambda x:x["cpu_cores_effective"]); price=round(float(o["min_bid"])*1.12,3); o["bid"]=price
worst=price*MIN/60+6*float(o.get("inet_down_cost") or 0)+1*float(o.get("inet_up_cost") or 0)
say(f"{o['cpu_name']} {o['cpu_cores_effective']:.0f} threads, {o['cpu_ram']} MB, bid ${price}/h, at worst ${worst:.2f}"); assert worst<=0.60
f=D/time.strftime("%H%M%S"); f.mkdir(); sh=T.Ssh(f); label=f"cpu-trial-{int(time.time())}"; end=time.time()+60*MIN
lim=T.Limits(label="cpu-trial-",disk=30,bid=True); mid=None; dog=T.start_watchdog(label,end+60,T.KEY); t0=time.time()
def run(name,cmd,limit):
    sh.run("cat > /dev/null",5); p=subprocess.run(sh.cmd(sh.at,f"cat > /root/{name}.sh; cd /root; (nohup setsid bash {name}.sh > {name}.log 2>&1 < /dev/null; echo END >> {name}.log) > /dev/null 2>&1 &"),input=cmd.encode(),timeout=40)
    e=time.time()+limit
    while time.time()<min(e,end-60):
        time.sleep(8); rc,x=sh.run(f"cat /root/{name}.log")
        if rc==0 and x.rstrip().endswith("END"): (D/f"{name}.log").write_text(x); return x
    (D/f"{name}.log").write_text(sh.run(f"cat /root/{name}.log")[1]); raise T.Stop(name+" ran too long")
T.set_signals()
try:
    mid=T.rent(api,o,label,sh.pubkey,end,lim); say(f"machine {mid}")
    m=T.Machine(api,sh,mid,end,f,{}); m.wait_up(600); say("in")
    x=run("setup","""export DEBIAN_FRONTEND=noninteractive; apt-get update -qq; apt-get install -y -qq git build-essential curl python3-venv python3-pip pkg-config > /dev/null 2>&1
curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal > /dev/null 2>&1; . ~/.cargo/env; git clone -q --depth 1 https://github.com/dukky/rustduck.git rd; cd rd; RUSTFLAGS="-C target-cpu=native" cargo build --release -q 2>&1 | grep ^error; lscpu | grep -E "Model name|^CPU\\(s\\)|Socket|L3|NUMA node\\(s\\)"; cat /proc/loadavg; cat /sys/fs/cgroup/cpu.max; free -g | sed -n 2p
for n in 1 16 32 64 96 128; do for i in $(seq $n); do (echo "bench 13" | ./target/release/rustduck | grep -oE "[0-9]+ nps" | tail -1) & done > /tmp/n; wait; awk -v n=$n '{s+=$1} END {printf "copies %d total %.1fM nps, each %.0fk\\n", n, s/1e6, s/NR/1e3}' /tmp/n; done
""",900); print(x,flush=True)
    pw=(D/"pw").read_text().strip()
    subprocess.run(sh.cmd(sh.at,"umask 077; cat > /root/.ob-worker"),input=pw.encode(),timeout=30,check=True)
    subprocess.run(sh.cmd(sh.at,"cat > /root/w.sh"),input=f"""set -e
. ~/.cargo/env; mkdir -p ~/obworker; cd ~/obworker; git clone -q --depth 1 https://github.com/AndyGrant/OpenBench.git src; python3 -m venv .venv; . .venv/bin/activate; pip install -q -r src/Client/requirements.txt; cd src/Client
export PYTHONUNBUFFERED=1 OPENBENCH_USERNAME=rental OPENBENCH_PASSWORD="$(cat ~/.ob-worker)"; rm ~/.ob-worker
exec python3 client.py -S https://openbench.duk.im -T {THR} -N 1 -I rental
""".encode(),timeout=30,check=True)
    sh.run("cd /root; (nohup setsid bash w.sh > w.log 2>&1 < /dev/null &)"); say(f"worker with {THR} threads started")
    while time.time()<end-90 and not (D/"STOP").exists():
        time.sleep(30); rc,x=sh.run("tail -c 1500 /root/w.log; cat /proc/loadavg"); (D/"w.log").write_text(x)
        if api.instance(mid) is None: say("INTERRUPTED: the machine is gone"); break
except (T.Stop,T.ApiError,T.Interrupted,Exception) as e: say(f"PROBLEM: {type(e).__name__} {str(e)[:300]}")
finally:
    for s in (signal.SIGINT,signal.SIGTERM,signal.SIGHUP): signal.signal(s,signal.SIG_IGN)
    ids={mid} if mid else set()
    try: ids|={int(i["id"]) for i in api.labelled(label)}
    except Exception as e: say(str(e))
    ok=all([api.destroy(i) for i in ids]); 
    if ok: dog.terminate()
    say(f"machine destroyed: {ok}, {(time.time()-t0)/60:.0f} minutes, about ${price*(time.time()-t0)/3600:.2f} + traffic; credit {api.credit()}"); say("CPURENT END")
