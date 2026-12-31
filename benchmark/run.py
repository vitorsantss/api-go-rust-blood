import subprocess, time, os, statistics as st, resource, json
env=dict(os.environ, GOAMD64="v3")
def t(cmd,cwd=".",n=1,pre=None):
    r=[]
    for k in range(n):
        if pre: pre(k)
        a=time.perf_counter(); p=subprocess.run(cmd,cwd=cwd,env=env,capture_output=True,text=True); r.append(time.perf_counter()-a)
        assert p.returncode==0,(cmd,p.stdout,p.stderr)
    return r
def touch(path,c):
    base=open(path).read()
    def f(k): open(path,'w').write(base+f"\n{c} edit {time.time_ns()}\n")
    return base,f
builds={"blood":(["blood","build","--release","-o","../bin_blood"],"bl","bl/main.blood","//"),
"rust":(["rustc","-Copt-level=3","-Ctarget-cpu=x86-64-v3","-o","../bin_rust","main.rs"],"rs","rs/main.rs","//"),
"rust+checks":(["rustc","-Copt-level=3","-Ctarget-cpu=x86-64-v3","-Coverflow-checks=yes","-o","../bin_rustc","main.rs"],"rs","rs/main.rs","//"),
"go":(["go","build","-o","../bin_go","."],"go","go/main.go","//")}
print("BUILD (first, then median of 5 real edits: change a literal)")
import re
for name,(cmd,cwd,path,c) in builds.items():
    first=t(cmd,cwd)[0]; base=open(path).read()
    def pre(k): open(path,'w').write(base.replace("12345",str(12350+k)))
    e=t(cmd,cwd,5,pre); open(path,'w').write(base); t(cmd,cwd)
    print(f"{name:12} first {first:.2f}s edit {st.median(e):.2f}s size {os.path.getsize('bin_'+{'blood':'blood','rust':'rust','rust+checks':'rustc','go':'go'}[name])/1024:.0f}KB")
base=open("bl/main.blood").read()
def pre(k): open("bl/main.blood",'w').write(base.replace("12345",str(12360+k)))
print("blood check after edit",round(st.median(t(["blood","check"],"bl",5,pre)),3)); open("bl/main.blood",'w').write(base)
base=open("go/main.go").read()
def pre(k): open("go/main.go",'w').write(base.replace("12345",str(12360+k)))
print("go vet after edit",round(st.median(t(["go","vet","."],"go",5,pre)),3)); open("go/main.go",'w').write(base)
base=open("rs/main.rs").read()
def pre(k): open("rs/main.rs",'w').write(base.replace("12345",str(12360+k)))
print("rustc metadata-only after edit",round(st.median(t(["rustc","--emit=metadata","-o","/tmp/m.rmeta","main.rs"],"rs",5,pre)),3)); open("rs/main.rs",'w').write(base)
run={"blood":["./bin_blood"],"rust":["./bin_rust"],"rust+checks":["./bin_rustc"],"go":["./bin_go"],"python":["python3","py/bench.py"]}
def measure(cmd):
    a=time.perf_counter(); p=subprocess.Popen(cmd,stdout=subprocess.PIPE); out=p.stdout.read(); _,s,ru=os.wait4(p.pid,0); d=time.perf_counter()-a
    assert s==0; return d,ru.ru_maxrss/1024,out.decode().strip()
for task in ["mandel","sieve","map","sort","sortu"]:
    data={k:[] for k in run}; n=20 if task is None else 9
    if task=="sortu": data={k:[] for k in run if k not in("go","python")}
    for r in range(n):
        for k,c in run.items():
            if k not in data: continue
            if k=="python" and task and r>=3: continue
            data[k].append(measure(c+([task] if task else [])))
    print("==",task or "startup")
    for k,v in data.items():
        ds=[x[0]*1000 for x in v]
        print(f"{k:12} median {st.median(ds):9.1f}ms min {min(ds):9.1f} max {max(ds):9.1f} rss {st.median(x[1] for x in v):6.1f}MB out {set(x[2] for x in v)}")
