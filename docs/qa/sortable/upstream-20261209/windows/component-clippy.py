from pathlib import Path
import datetime, hashlib, json, os, shutil, subprocess, traceback
ROOT=Path("W:/worktrees/gpui-contributions-20261207")
SOURCE=ROOT/"gpui-kit-clean-4be8bc32-20261209"
OUT=ROOT/"qualification-clean-4be8bc32-20261209"
TARGET=ROOT/"target-kit"
RECEIPT=OUT/"validation.json"
INITIAL=OUT/"validation-initial-8-gates.json"
HEAD="4be8bc324007e579ed6d8f8aac2b151cbd951110"
TREE="a823107e0cd068823390518c7c846551ba50e29a"
WRAPPER=OUT/"rustc-workspace-4be8bc32.exe"
GIT=shutil.which("git")
CARGO=shutil.which("cargo")
def now(): return datetime.datetime.now(datetime.timezone.utc).isoformat()
def digest(path):
    h=hashlib.sha256()
    with Path(path).open("rb") as f:
        for part in iter(lambda:f.read(1024*1024),b""): h.update(part)
    return h.hexdigest()
def git(*args): return subprocess.check_output([GIT,"--no-optional-locks","-C",str(SOURCE),*args],text=True).strip()
def guard():
    if git("rev-parse","HEAD")!=HEAD or git("rev-parse","HEAD^{tree}")!=TREE or git("status","--porcelain=v1"):
        raise RuntimeError("Exact source is no longer clean")
    if digest(WRAPPER)!=state["wrapper"]["binarySha256"]: raise RuntimeError("Wrapper bytes changed")
def save():
    temporary=RECEIPT.with_suffix(".json.tmp")
    temporary.write_text(json.dumps(state,indent=2)+"\n",encoding="utf-8")
    temporary.replace(RECEIPT)
state=json.loads(RECEIPT.read_text(encoding="utf-8"))
if state.get("sourceHead")!=HEAD or state.get("sourceTree")!=TREE or not state.get("complete") or len(state.get("steps",[]))!=8:
    raise RuntimeError("Exact successful eight-gate receipt required")
if INITIAL.exists(): raise RuntimeError("Additional gate attempt already exists; reconcile")
guard()
for key in ("RUSTC_WRAPPER","RUSTC_WORKSPACE_WRAPPER","CARGO_INCREMENTAL","CARGO_PROFILE_DEV_DEBUG","CARGO_PROFILE_TEST_DEBUG"):
    if os.environ.get(key): raise RuntimeError("Unexpected inherited override: "+key)
shutil.copy2(RECEIPT,INITIAL)
state["initialEightGateReceiptSha256"]=digest(INITIAL)
state["additionalScope"]="Primary-package production gpui-component library Clippy for both backends"
state["additionalStartedUtc"]=now()
state["complete"]=False
state["inheritedProfileOverridesObserved"]={"CARGO_INCREMENTAL":None,"CARGO_PROFILE_DEV_DEBUG":None,"CARGO_PROFILE_TEST_DEBUG":None}
environment=os.environ.copy()
environment.update(state["environment"])
save()
try:
    for backend in ("gpui-pre","gpui-fast"):
        guard()
        name=backend+"-component-clippy"
        log=OUT/(name+".log")
        if log.exists(): raise RuntimeError("Gate log already exists")
        argv=[CARGO,"+1.100.0","clippy","-p","gpui-component","--lib","--no-default-features","--features",backend+",test-support","--locked","--target-dir",str(TARGET),"-j2","--","-D","warnings"]
        step={"name":name,"argv":argv,"cwd":str(SOURCE),"backend":backend,"startedUtc":now(),"log":str(log)}
        state["activeStep"]=name
        save()
        print(json.dumps({"started":name,"time":step["startedUtc"]}),flush=True)
        with log.open("wb") as stream:
            child=subprocess.Popen(argv,cwd=SOURCE,env=environment,stdout=stream,stderr=subprocess.STDOUT,creationflags=subprocess.CREATE_NO_WINDOW)
            state["activePid"]=child.pid
            save()
            step["exitCode"]=child.wait()
        step["finishedUtc"]=now()
        step["logSha256"]=digest(log)
        step["testResults"]=[]
        step["executables"]=[]
        state["steps"].append(step)
        state["activeStep"]=None
        state["activePid"]=None
        save()
        print(json.dumps({"finished":name,"exitCode":step["exitCode"],"logSha256":step["logSha256"]}),flush=True)
        if step["exitCode"]: raise RuntimeError("Production Component Clippy failed: "+backend)
    guard()
    state["sourceCleanAfter"]=True
    state["cargoLockSha256After"]=digest(SOURCE/"Cargo.lock")
    if state["cargoLockSha256After"]!=state["cargoLockSha256"]: raise RuntimeError("Cargo.lock changed")
    state["complete"]=True
    state["finishedUtc"]=now()
    save()
    print(json.dumps({"complete":True,"head":HEAD,"steps":len(state["steps"])}),flush=True)
except BaseException as error:
    state["error"]=str(error)
    state["traceback"]=traceback.format_exc()
    state["stoppedUtc"]=now()
    save()
    print(json.dumps({"complete":False,"error":str(error)}),flush=True)
    raise
