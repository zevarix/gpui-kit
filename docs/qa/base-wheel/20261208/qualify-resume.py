from pathlib import Path
import subprocess,json,os,datetime,shutil,hashlib,plistlib,sys,re
root=Path("/Users/pederklockmann/gpui-sortable-candidates/20261208-scroll-lifecycle")
repo=Path("/Users/pederklockmann/source/worktrees/gpui-kit-scroll-lifecycle-20261208")
target=Path('/Users/pederklockmann/gpui-sortable-candidates/20261208-3e853367/target')
expected=sys.argv[1]
env=dict(os.environ,PATH='/Users/pederklockmann/.cargo/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin',DEVELOPER_DIR='/Applications/Xcode.app/Contents/Developer',CARGO_TARGET_DIR=str(target),CARGO_INCREMENTAL='0',CARGO_PROFILE_DEV_DEBUG='0',CARGO_PROFILE_TEST_DEBUG='0',CARGO_BUILD_JOBS='2')
cargo=['/Users/pederklockmann/.cargo/bin/cargo','+1.100.1']
files=['crates/base/src/scroll_bounce.rs','crates/base/src/overscroll.rs','crates/base/src/input/base/element.rs','crates/base/src/input/base/state.rs','crates/base/src/virtual_list.rs']
def now():return datetime.datetime.now(datetime.timezone.utc).isoformat()
def git(*args):return subprocess.check_output(['git',*args],cwd=repo)
def guard():
 assert git('rev-parse','HEAD').decode().strip()==expected
 assert not git('diff','HEAD','--'), 'Tracked source changed during qualification'
def failures(path):
 content=path.read_text()
 if '\nfailures:\n\n' not in content:return []
 tail=content.rsplit('\nfailures:\n\n',1)[1].split('\ntest result:',1)[0]
 return sorted(x.strip() for x in tail.splitlines() if x.startswith('    '))
guard()
baseline=json.loads((root/'baseline-regressions-status.json').read_text())
assert baseline.get('complete'), 'Baseline attribution still running'
baseline_clippy=json.loads((root/'baseline-clippy-status.json').read_text())
assert baseline_clippy.get('complete')
old_status_path=root/'final-status.json'
old_bytes=old_status_path.read_bytes()
previous=json.loads(old_bytes)
assert previous['source']==expected and previous.get('error')=='pre-base-clippy failed'
archive=root/'final-attempt-1-status.json'
assert not archive.exists()
archive.write_bytes(old_bytes)
s=previous
s.pop('error',None);s.pop('ended',None);s.pop('complete',None)
s.update(runner_pid=os.getpid(),resumed_at=now(),resumed_from={'path':archive.name,'sha256':hashlib.sha256(old_bytes).hexdigest()},broad_test_clippy_policy='Preserve raw -D warnings failures; allow only baseline diagnostic fingerprints. Production-library and integration Clippy must pass.')

def save():(root/'final-status.json').write_text(json.dumps(s,indent=2)+'\n')
def lint_fingerprints(path):
 blocks=re.split(r'(?m)^error:',path.read_text())[1:]
 out=[]
 for block in blocks:
  lines=block.splitlines();message=lines[0].strip()
  if message.startswith('could not compile '):continue
  location=re.search(r'-->\s+(crates/[^:\n]+):[0-9]+:[0-9]+',block)
  code=re.search(r'(?m)^\s*[0-9]+\s+\|\s*(.+)$',block)
  out.append({'message':message,'path':location.group(1) if location else None,'code':code.group(1).strip() if code else None})
 return sorted(out,key=lambda x:json.dumps(x,sort_keys=True))
def classify_lints(row,path,backend):
 baseline_path=root/'logs'/(backend+'-baseline-base-tests-clippy.log')
 expected_lints=lint_fingerprints(baseline_path);actual_lints=lint_fingerprints(path)
 new=[x for x in actual_lints if x not in expected_lints]
 row.update(baseline_diagnostics=expected_lints,diagnostics=actual_lints,new_diagnostics=new,baseline_log_sha256=hashlib.sha256(baseline_path.read_bytes()).hexdigest(),baseline_diagnostics_resolved=[x for x in expected_lints if x not in actual_lints],raw_command_passed=row['exit_code']==0)
 if new or (row['exit_code']!=0 and not actual_lints):raise RuntimeError(row['name']+' has new or unexplained diagnostics')

def step(label,args,baseline_failure_backend=None,baseline_clippy_backend=None):
 guard()
 existing=next((x for x in s['steps'] if x['name']==label),None)
 if existing is not None:
  assert existing['command']==args, 'Refuse to reuse a different command'
  if existing.get('exit_code')==0:return
  if baseline_clippy_backend:
   classify_lints(existing,root/'logs'/(label+'.log'),baseline_clippy_backend);save();return
  raise RuntimeError('Unclassified prior step '+label)
 if shutil.disk_usage(root).free<3*1024**3:raise RuntimeError('Less than 3 GiB free before '+label)
 row={'name':label,'command':args,'started':now()}
 s['steps'].append(row);save()
 path=root/'logs'/(label+'.log')
 with path.open('w') as log:
  p=subprocess.Popen(args,cwd=repo,env=env,stdout=log,stderr=subprocess.STDOUT)
  row['pid']=p.pid;save();row['exit_code']=p.wait()
 row.update(ended=now(),log_sha256=hashlib.sha256(path.read_bytes()).hexdigest(),test_results=re.findall(r'test result: .*',path.read_text()))
 if baseline_failure_backend:
  expected_failures=failures(root/(baseline_failure_backend+'-baseline-scroll.log'))
  actual_failures=failures(path)
  new_failures=sorted(set(actual_failures)-set(expected_failures))
  row.update(baseline_failures=expected_failures,failures=actual_failures,failures_match_baseline=actual_failures==expected_failures,new_failures=new_failures,baseline_failures_resolved=sorted(set(expected_failures)-set(actual_failures)))
  save()
  if new_failures or (row['exit_code']!=0 and not actual_failures):raise RuntimeError(label+' has a new or unexplained failure')
 elif baseline_clippy_backend:
  classify_lints(row,path,baseline_clippy_backend);save()
 else:
  save()
  if row['exit_code']!=0:raise RuntimeError(label+' failed')
 guard()
def package(backend):
 guard()
 dest=root/backend;dest.mkdir();(dest/'target').mkdir()
 shutil.copytree(repo/'themes',dest/'themes')
 bundle=dest/'GPUIComponentStory.app'
 (bundle/'Contents'/'MacOS').mkdir(parents=True)
 binary=bundle/'Contents'/'MacOS'/'gpui-component-story'
 shutil.copy2(target/'debug'/'gpui-component-story',binary)
 info={'CFBundleExecutable':'gpui-component-story','CFBundleIdentifier':'com.longbridge.gpui-component-story','CFBundleName':'GPUI Component Story','CFBundleVersion':'1.0','CFBundlePackageType':'APPL','NSPrincipalClass':'NSApplication','NSHighResolutionCapable':True}
 (bundle/'Contents'/'Info.plist').write_bytes(plistlib.dumps(info))
 subprocess.run(['/usr/bin/codesign','--sign','-','--force',str(bundle)],check=True)
 receipt={'backend':backend,'source':s['source'],'tree':s['tree'],'binary':str(binary),'sha256':hashlib.sha256(binary.read_bytes()).hexdigest(),'size':binary.stat().st_size,'themes':{str(p.relative_to(dest)):hashlib.sha256(p.read_bytes()).hexdigest() for p in (dest/'themes').rglob('*') if p.is_file()},'signing':'local ad-hoc test bundle; no certificate or notarization'}
 (dest/'artifact.json').write_text(json.dumps(receipt,indent=2)+'\n')
 s.setdefault('artifacts',{})[backend]=receipt;save()
save()
try:
 step('scoped-format',['/Users/pederklockmann/.cargo/bin/rustup','run','1.100.1','rustfmt','--edition','2024','--check',*files])
 step('whitespace',['git','diff','--check','4d9c441198367a5b138fb046ab587cc1523a3ec7','HEAD'])
 for backend,base_features,kit_features,build_features in [('pre','gpui-pre,test-support','test-support','rust-embed/debug-embed'),('fast','gpui-fast,test-support','gpui-fast,test-support','rust-embed/debug-embed,gpui-component-story/gpui-fast')]:
  base=cargo+['test','-p','gpui-base','--lib','--no-default-features','--features',base_features,'--locked']
  for test_filter in ['wheel_lifecycle','wheel_input_boundaries','wheel_sibling_interruption']:
   step(backend+'-'+test_filter,base+[test_filter,'--','--nocapture','--test-threads=1'])
  step(backend+'-base-scroll',base+['scroll','--','--nocapture','--test-threads=1','--skip','wheel_lifecycle','--skip','wheel_input_boundaries','--skip','wheel_sibling_interruption'],baseline_failure_backend=backend)
  step(backend+'-base-clippy',cargo+['clippy','-p','gpui-base','--lib','--tests','--no-default-features','--features',base_features,'--locked','--','-D','warnings'],baseline_clippy_backend=backend)
  step(backend+'-base-lib-clippy',cargo+['clippy','-p','gpui-base','--lib','--no-default-features','--features',base_features,'--locked','--','-D','warnings'])
  step(backend+'-public-probes',cargo+['test','-p','gpui-kit','--test','scroll_bounce_merge_probe','--test','textarea_scroll_bounce_refresh_probe','--test','scroll_bounce_sibling_interruption_probe','--features',kit_features,'--locked','--','--nocapture','--test-threads=1'])
  step(backend+'-new-start-probe',cargo+['test','-p','gpui-kit','--test','scroll_new_gesture_probe','--features',kit_features,'--locked','a_new_child_gesture_retires_the_old_outer_drag','--','--nocapture','--test-threads=1'])
  step(backend+'-sortable-tests',cargo+['test','-p','gpui-kit','--test','integration','--features',kit_features,'--locked','sortable'])
  step(backend+'-integration-clippy',cargo+['clippy','-p','gpui-kit','--test','integration','--features',kit_features,'--locked','--','-D','warnings'])
  step(backend+'-story-build',cargo+['build','-p','gpui-component-story','-p','gpui-kit-assets','--no-default-features','--features',build_features,'--locked','-j2'])
  package(backend)
 s['complete']=True
except Exception as e:s['error']=str(e)
finally:s['ended']=now();save()
sys.exit(0 if s.get('complete') else 1)
