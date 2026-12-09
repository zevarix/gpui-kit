import datetime, hashlib, json, os, pathlib, re, shutil, subprocess, sys, traceback
WORK=pathlib.Path('/Users/pederklockmann/source/worktrees/gpui-kit-sortable-upstream-20261209')
OUT=pathlib.Path('/Users/pederklockmann/gpui-sortable-candidates/20261209-clean-4be8bc32')
TARGET=pathlib.Path('/Users/pederklockmann/gpui-sortable-candidates/20261208-3e853367/target')
HEAD='4be8bc324007e579ed6d8f8aac2b151cbd951110'
TREE='a823107e0cd068823390518c7c846551ba50e29a'
BASE='67b36e114e8c0a9b84f30719ade0d307207598a5'
CARGO='/Users/pederklockmann/.cargo/bin/cargo'
RUSTUP='/Users/pederklockmann/.cargo/bin/rustup'
WRAPPER=OUT/'rustc-workspace-4be8bc32.sh'
ENV=dict(os.environ)
ENV['PATH']='/Users/pederklockmann/.cargo/bin:'+ENV.get('PATH','')
ENV.update({'DEVELOPER_DIR':'/Applications/Xcode.app/Contents/Developer','CARGO_INCREMENTAL':'0','CARGO_PROFILE_DEV_DEBUG':'0','CARGO_PROFILE_TEST_DEBUG':'0','CARGO_BUILD_JOBS':'2'})
ENV['CARGO_TARGET_DIR']=str(TARGET)
ENV['RUSTC_WORKSPACE_WRAPPER']=str(WRAPPER)
STATE={'schema':1,'candidate':HEAD,'tree':TREE,'base':BASE,'platform':'Intel macOS','toolchain':'1.100.1','target_dir':str(TARGET),'wrapper':str(WRAPPER),'started_at':datetime.datetime.now(datetime.timezone.utc).isoformat(),'state':'running','steps':[]}
def sha(path):
    h=hashlib.sha256()
    with open(path,'rb') as stream:
        for block in iter(lambda:stream.read(1024*1024),b''):h.update(block)
    return h.hexdigest()
def save():
    tmp=OUT/'status.tmp'
    tmp.write_text(json.dumps(STATE,indent=2)+'\n')
    tmp.replace(OUT/'status.json')
def git(*args):
    return subprocess.check_output(['git','-C',str(WORK),*args],text=True).strip()
def guard():
    assert git('rev-parse','HEAD')==HEAD
    assert git('rev-parse','HEAD^{tree}')==TREE
    assert not git('status','--porcelain=v1')
    assert WRAPPER.read_bytes()==b'#!/bin/sh\nexec "$@"\n'
    assert shutil.disk_usage(OUT).free>4*1024**3, 'Less than 4 GiB free before step'
def run(name,args,expected=None):
    guard()
    item={'name':name,'command':args,'started_at':datetime.datetime.now(datetime.timezone.utc).isoformat(),'free_before':shutil.disk_usage(OUT).free}
    STATE['steps'].append(item);save()
    path=OUT/(name+'.log')
    with path.open('wb') as log:
        process=subprocess.Popen(args,cwd=WORK,env=ENV,stdout=log,stderr=subprocess.STDOUT)
        item['pid']=process.pid;save()
        code=process.wait()
    item['exit_code']=code
    item['finished_at']=datetime.datetime.now(datetime.timezone.utc).isoformat()
    item['log_sha256']=sha(path)
    item['free_after']=shutil.disk_usage(OUT).free
    text=path.read_text(errors='replace')
    item['summaries']=[line for line in text.splitlines() if line.startswith('test result:') or 'Finished ' in line]
    binaries=[]
    for value in re.findall(r'Running .*?\((.+)\)',text):
        executable=pathlib.Path(value)
        if not executable.is_absolute():executable=WORK/executable
        if executable.is_file():binaries.append({'path':str(executable),'sha256':sha(executable),'bytes':executable.stat().st_size})
    item['test_executables']=binaries
    save()
    if code:raise RuntimeError(name+' exited '+str(code))
    if expected is not None:
        totals=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed;',text)
        assert any(int(p)==expected and int(f)==0 for p,f in totals), (name,'unexpected test count',totals)
    guard()
    if name.endswith('-story-build'):
        backend=name.split('-')[0]
        source=TARGET/'debug/gpui-component-story'
        target=OUT/backend/'gpui-component-story'
        target.parent.mkdir()
        shutil.copy2(source,target)
        item['story_executable']={'path':str(target),'sha256':sha(target),'bytes':target.stat().st_size}
        save()
try:
    guard()
    STATE['source_files']={path:{'git_blob':git('rev-parse','HEAD:'+path),'sha256':sha(WORK/path)} for path in git('diff','--name-only',BASE,HEAD).splitlines()}
    STATE['rustc']=subprocess.check_output([RUSTUP,'run','1.100.1','rustc','-vV'],text=True)
    STATE['manifest_lock_sha256']={path:sha(WORK/path) for path in ['Cargo.toml','Cargo.lock','crates/component/Cargo.toml','crates/kit/Cargo.toml','crates/story/Cargo.toml']}
    STATE['wrapper_sha256']=sha(WRAPPER)
    STATE['environment_overrides']={key:ENV[key] for key in ['DEVELOPER_DIR','CARGO_INCREMENTAL','CARGO_PROFILE_DEV_DEBUG','CARGO_PROFILE_TEST_DEBUG','CARGO_BUILD_JOBS','CARGO_TARGET_DIR','RUSTC_WORKSPACE_WRAPPER']}
    STATE['supersedes_interrupted_attempt']='attempt-1'
    lock=(WORK/'Cargo.lock').read_text()
    STATE['locked_gpui_packages']={re.search(r'^name = "([^"]+)"',block,re.M).group(1):re.search(r'^version = "([^"]+)"',block,re.M).group(1) for block in lock.split('[[package]]') if re.search(r'^name = "gpui[^\"]*"',block,re.M)}
    save()
    rust=[path for path in STATE['source_files'] if path.endswith('.rs')]
    run('format',[RUSTUP,'run','1.100.1','rustfmt','--check','--edition','2024','--config','skip_children=true',*rust])
    run('whitespace',['git','diff','--check',BASE,HEAD])
    for backend in ['pre','fast']:
        feature='gpui-'+backend
        run(backend+'-component-tests',[CARGO,'+1.100.1','test','-p','gpui-component','--lib','--no-default-features','--features',feature+',test-support','--locked','-j','2','sortable::','--','--nocapture','--test-threads=1'],4)
        run(backend+'-integration-tests',[CARGO,'+1.100.1','test','-p','gpui-kit','--test','integration','--no-default-features','--features',feature+',component,assets,test-support','--locked','-j','2','sortable','--','--nocapture','--test-threads=1'],28)
        run(backend+'-integration-clippy',[CARGO,'+1.100.1','clippy','-p','gpui-kit','--test','integration','--no-default-features','--features',feature+',component,assets,test-support','--locked','-j','2','--','-D','warnings'])
        features='rust-embed/debug-embed'+(',gpui-component-story/gpui-fast' if backend=='fast' else '')
        run(backend+'-story-build',[CARGO,'+1.100.1','build','-p','gpui-component-story','-p','gpui-kit-assets','--no-default-features','--features',features,'--locked','-j','2'])
    guard()
    STATE['state']='passed'
    STATE['finished_at']=datetime.datetime.now(datetime.timezone.utc).isoformat()
    save()
except BaseException as error:
    STATE['state']='failed'
    STATE['error']=str(error)
    STATE['traceback']=traceback.format_exc()
    STATE['finished_at']=datetime.datetime.now(datetime.timezone.utc).isoformat()
    save()
    raise
