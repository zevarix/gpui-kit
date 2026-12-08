from pathlib import Path
import subprocess,json,os,datetime,hashlib,sys,re
root=Path("/Users/pederklockmann/gpui-sortable-candidates/20261208-scroll-lifecycle")
repo=Path('/Users/pederklockmann/source/worktrees/gpui-kit-base-wheel-upstream-20261208')
expected='c35e463cc60ac8dd760e5a145c37bd23950191d9'
env=dict(os.environ,PATH='/Users/pederklockmann/.cargo/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin',DEVELOPER_DIR='/Applications/Xcode.app/Contents/Developer',CARGO_TARGET_DIR='/Users/pederklockmann/gpui-sortable-candidates/20261208-3e853367/target',CARGO_INCREMENTAL='0',CARGO_PROFILE_DEV_DEBUG='0',CARGO_PROFILE_TEST_DEBUG='0',CARGO_BUILD_JOBS='2')
files=['crates/base/src/scroll_bounce.rs','crates/base/src/overscroll.rs','crates/base/src/input/base/element.rs','crates/base/src/input/base/state.rs','crates/base/src/virtual_list.rs']
def now():return datetime.datetime.now(datetime.timezone.utc).isoformat()
def git(*args):return subprocess.check_output(['git',*args],cwd=repo)
def guard():
 assert git('rev-parse','HEAD').decode().strip()==expected
 assert not git('status','--porcelain')
guard()
combined=json.loads((root/'final-status.json').read_text())
assert combined.get('complete'), 'Combined automated qualification must finish before using the shared target'
assert not (root/'focused-checks-status.json').exists()
s={'source':expected,'tree':git('rev-parse','HEAD^{tree}').decode().strip(),'source_sha256':{p:hashlib.sha256((repo/p).read_bytes()).hexdigest() for p in files},'runner_pid':os.getpid(),'started':now(),'steps':[]}
assert s['source_sha256']==combined['source_sha256']
def save():(root/'focused-checks-status.json').write_text(json.dumps(s,indent=2)+'\n')
def step(label,args):
 guard();row={'name':label,'command':args,'started':now()};s['steps'].append(row);save();path=root/'logs'/(label+'.log')
 with path.open('w') as log:
  p=subprocess.Popen(args,cwd=repo,env=env,stdout=log,stderr=subprocess.STDOUT);row['pid']=p.pid;save();row['exit_code']=p.wait()
 row.update(ended=now(),log_sha256=hashlib.sha256(path.read_bytes()).hexdigest(),test_results=re.findall(r'test result: .*',path.read_text()));save()
 if row['exit_code']!=0:raise RuntimeError(label+' failed')
 guard()
save()
try:
 for backend,features in [('pre','gpui-pre,test-support'),('fast','gpui-fast,test-support')]:
  for test_filter in ['wheel_lifecycle','wheel_input_boundaries','wheel_sibling_interruption']:
   step('focused-'+backend+'-'+test_filter,['/Users/pederklockmann/.cargo/bin/cargo','+1.100.1','test','-p','gpui-base','--lib','--no-default-features','--features',features,'--locked',test_filter,'--','--nocapture','--test-threads=1'])
  step('focused-'+backend+'-base-clippy',['/Users/pederklockmann/.cargo/bin/cargo','+1.100.1','clippy','-p','gpui-base','--lib','--no-default-features','--features',features,'--locked','--','-D','warnings'])
 s['complete']=True
except Exception as e:s['error']=str(e)
finally:s['ended']=now();save()
sys.exit(0 if s.get('complete') else 1)
