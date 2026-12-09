from pathlib import Path
import datetime, hashlib, json, os, re, shutil, subprocess, sys, traceback
ROOT = Path("W:/worktrees/gpui-contributions-20261207")
SOURCE = ROOT / "gpui-kit-clean-4be8bc32-20261209"
OUT = ROOT / "qualification-clean-4be8bc32-20261209"
TARGET = ROOT / "target-kit"
HEAD = "4be8bc324007e579ed6d8f8aac2b151cbd951110"
TREE = "a823107e0cd068823390518c7c846551ba50e29a"
PARENT = "67b36e114e8c0a9b84f30719ade0d307207598a5"
RECEIPT = OUT / "validation.json"
TOOLCHAIN = "+1.100.0"
WRAPPER_SOURCE = OUT / "rustc-workspace-4be8bc32.rs"
WRAPPER = OUT / "rustc-workspace-4be8bc32.exe"
CARGO = shutil.which("cargo")
RUSTC = shutil.which("rustc")
GIT = shutil.which("git")
def now():
    return datetime.datetime.now(datetime.timezone.utc).isoformat()
def digest(path):
    h = hashlib.sha256()
    with Path(path).open("rb") as f:
        for part in iter(lambda: f.read(1024*1024), b""): h.update(part)
    return h.hexdigest()
def git(*args):
    return subprocess.check_output([GIT, "--no-optional-locks", "-C", str(SOURCE), *args], text=True).strip()
def guard():
    if git("rev-parse","HEAD") != HEAD or git("rev-parse","HEAD^{tree}") != TREE or git("rev-parse","HEAD^") != PARENT:
        raise RuntimeError("Exact source revision changed")
    if git("status","--porcelain=v1"):
        raise RuntimeError("Source is not clean")
    if shutil.disk_usage(TARGET).free < 5*1024**3:
        raise RuntimeError("Less than 5 GiB free on target volume")
def save():
    temporary = RECEIPT.with_suffix(".json.tmp")
    temporary.write_text(json.dumps(state, indent=2)+"\n", encoding="utf-8")
    temporary.replace(RECEIPT)
def executable_records(log_text):
    found = set()
    for line in log_text.splitlines():
        if "Running" not in line: continue
        for candidate in re.findall(r"\(([^()\r\n]+\.exe)\)", line):
            path = Path(candidate)
            if not path.is_absolute(): path = SOURCE / path
            if path.is_file(): found.add(path)
    return [{"path":str(p),"bytes":p.stat().st_size,"sha256":digest(p)} for p in sorted(found)]
def run_gate(name, argv, expected=None, backend=None):
    guard()
    log = OUT / (name+".log")
    if log.exists(): raise RuntimeError("Gate log already exists: "+name)
    step = {"name":name,"argv":argv,"cwd":str(SOURCE),"startedUtc":now(),"log":str(log),"backend":backend}
    state["activeStep"] = name
    save()
    print(json.dumps({"started":name,"time":step["startedUtc"]}), flush=True)
    with log.open("wb") as stream:
        child = subprocess.Popen(argv, cwd=SOURCE, env=environment, stdout=stream, stderr=subprocess.STDOUT, creationflags=subprocess.CREATE_NO_WINDOW)
        state["activePid"] = child.pid
        save()
        step["exitCode"] = child.wait()
    text = log.read_text(encoding="utf-8", errors="replace")
    step["finishedUtc"] = now()
    step["logSha256"] = digest(log)
    step["testResults"] = [
        {"passed":int(p),"failed":int(f),"ignored":int(i),"filtered":int(n)}
        for p,f,i,n in re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out", text)
    ]
    step["executables"] = executable_records(text)
    state["steps"].append(step)
    state["activeStep"] = None
    state["activePid"] = None
    save()
    print(json.dumps({"finished":name,"exitCode":step["exitCode"],"tests":step["testResults"],"logSha256":step["logSha256"]}), flush=True)
    if step["exitCode"] != 0: raise RuntimeError("Gate failed: "+name)
    if expected is not None and (len(step["testResults"]) != 1 or step["testResults"][0]["passed"] != expected or step["testResults"][0]["failed"] != 0):
        raise RuntimeError("Unexpected test count for "+name)
    guard()
def cargo_args(verb, package, tail):
    return [CARGO,TOOLCHAIN,verb,"-p",package,"--locked","--target-dir",str(TARGET),"-j2",*tail]
if RECEIPT.exists(): raise RuntimeError("Receipt exists; reconcile instead of replaying")
if not all((CARGO,RUSTC,GIT)): raise RuntimeError("Required command unavailable")
guard()
state = {"sourceHead":HEAD,"sourceTree":TREE,"parent":PARENT,"source":str(SOURCE),"target":str(TARGET),"toolchain":"1.100.0","startedUtc":now(),"complete":False,"activeStep":None,"activePid":None,"steps":[],"variants":[]}
environment = os.environ.copy()
if environment.get("RUSTC_WRAPPER") or environment.get("RUSTC_WORKSPACE_WRAPPER"):
    raise RuntimeError("An inherited compiler wrapper appeared")
environment["RUSTC_WORKSPACE_WRAPPER"] = str(WRAPPER)
environment["CARGO_BUILD_JOBS"] = "2"
state["environment"] = {"RUSTC_WORKSPACE_WRAPPER":str(WRAPPER),"CARGO_BUILD_JOBS":"2"}
save()
try:
    wrapper_code = 'use std::{env, process::{Command, exit}};\nfn main() {\n    let mut args = env::args_os().skip(1);\n    let program = args.next().expect("compiler argument missing");\n    let status = Command::new(program).args(args).status().expect("compiler launch failed");\n    exit(status.code().unwrap_or(1));\n}\n'
    if WRAPPER_SOURCE.exists() or WRAPPER.exists(): raise RuntimeError("Wrapper already exists")
    WRAPPER_SOURCE.write_text(wrapper_code, encoding="utf-8", newline="\n")
    wrapper_command = [RUSTC,TOOLCHAIN,"--edition=2024","--crate-name","sortable_workspace_wrapper",str(WRAPPER_SOURCE),"-o",str(WRAPPER)]
    wrapper_result = subprocess.run(wrapper_command,cwd=OUT,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (OUT/"wrapper-build.log").write_bytes(wrapper_result.stdout)
    if wrapper_result.returncode: raise RuntimeError("Wrapper compilation failed")
    probe = subprocess.run([str(WRAPPER),RUSTC,TOOLCHAIN,"-Vv"],cwd=OUT,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (OUT/"wrapper-probe.log").write_bytes(probe.stdout)
    if probe.returncode: raise RuntimeError("Wrapper forwarding probe failed")
    state["wrapper"] = {"command":wrapper_command,"sourceSha256":digest(WRAPPER_SOURCE),"binarySha256":digest(WRAPPER),"probe":probe.stdout.decode(),"probeExitCode":probe.returncode}
    changed = git("diff","--name-only",PARENT,HEAD).splitlines()
    state["sourceFiles"] = []
    for name in changed:
        data = (SOURCE/name).read_bytes()
        state["sourceFiles"].append({"path":name,"gitBlob":git("rev-parse","HEAD:"+name),"rawSha256":hashlib.sha256(data).hexdigest(),"lfSha256":hashlib.sha256(data.replace(b"\r\n",b"\n")).hexdigest()})
    state["cargoLockSha256"] = digest(SOURCE/"Cargo.lock")
    import tomllib
    state["backendVersions"] = [{"name":p["name"],"version":p["version"]} for p in tomllib.loads((SOURCE/"Cargo.lock").read_text(encoding="utf-8"))["package"] if p["name"] in ("gpui-pre","gpui-fast")]
    save()
    for backend in ("gpui-pre","gpui-fast"):
        run_gate(backend+"-component-sortable",cargo_args("test","gpui-component",["--lib","--no-default-features","--features",backend+",test-support","sortable::","--","--nocapture","--test-threads=1"]),4,backend)
        features = backend+",component,assets,test-support"
        run_gate(backend+"-kit-sortable",cargo_args("test","gpui-kit",["--no-default-features","--features",features,"--test","integration","sortable","--","--nocapture","--test-threads=1"]),28,backend)
        run_gate(backend+"-integration-clippy",cargo_args("clippy","gpui-kit",["--no-default-features","--features",features,"--test","integration","--","-D","warnings"]),backend=backend)
        story_features = "rust-embed/debug-embed" + (",gpui-component-story/gpui-fast" if backend=="gpui-fast" else "")
        run_gate(backend+"-story-build",cargo_args("build","gpui-component-story",["-p","gpui-kit-assets","--no-default-features","--features",story_features]),backend=backend)
        destination = OUT/backend
        destination.mkdir()
        binary = destination/"gpui-component-story.exe"
        shutil.copy2(TARGET/"debug/gpui-component-story.exe",binary)
        shutil.copytree(SOURCE/"themes",destination/"themes")
        state["variants"].append({"backend":backend,"binary":str(binary),"binaryBytes":binary.stat().st_size,"binarySha256":digest(binary),"embeddedSvgAssets":True,"themeFiles":[{"path":str(p.relative_to(destination)),"sha256":digest(p)} for p in sorted((destination/"themes").rglob("*")) if p.is_file()]})
        save()
    guard()
    state["sourceCleanAfter"] = True
    state["cargoLockSha256After"] = digest(SOURCE/"Cargo.lock")
    if state["cargoLockSha256After"] != state["cargoLockSha256"]: raise RuntimeError("Cargo.lock changed")
    state["finishedUtc"] = now()
    state["complete"] = True
    save()
    print(json.dumps({"complete":True,"head":HEAD,"steps":len(state["steps"]),"variants":state["variants"]}),flush=True)
except BaseException as error:
    state["error"] = str(error)
    state["traceback"] = traceback.format_exc()
    state["stoppedUtc"] = now()
    save()
    print(json.dumps({"complete":False,"error":str(error),"receipt":str(RECEIPT)}),flush=True)
    raise
