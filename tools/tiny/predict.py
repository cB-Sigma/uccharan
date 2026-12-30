import torch,json,sys,time,math,random,torch.nn as nn
which,H,mins=sys.argv[1],int(sys.argv[2]),float(sys.argv[3]); torch.set_num_threads(2); torch.manual_seed(1); random.seed(1)
if which=='kok':
    D='data/sources/misaki/'; d={}
    for f in ('us_silver','us_gold'):
        for w,v in json.load(open(D+f+'.json')).items():
            if isinstance(v,dict): v=v.get('DEFAULT')
            if v: d[w]=v
else:
    d={}
    for l in open('build/tiny/dump.tsv'):
        c=l.rstrip('\n').split('\t'); d.setdefault(c[0],c[2])
P=[(w,v) for w,v in d.items() if len(w)<=24 and len(v)<=30]; print(which,'words',len(d),'used',len(P),flush=True)
ic={c:i+1 for i,c in enumerate(sorted({c for w,_ in P for c in w}))}; oc={c:i+2 for i,c in enumerate(sorted({c for _,v in P for c in v}))}
E,O=len(ic)+1,len(oc)+2  # out: 0 pad, 1 end/start
class M(nn.Module):
    def __init__(s):
        super().__init__(); s.e=nn.Embedding(E,32,0); s.enc=nn.GRU(32,H,batch_first=True,bidirectional=True); s.o=nn.Embedding(O,32); s.dec=nn.GRU(32,H,batch_first=True)
        s.q=nn.Linear(H,2*H,bias=False); s.mix=nn.Linear(3*H,H); s.out=nn.Linear(H,O)
    def forward(s,x,y):
        h,_=s.enc(s.e(x)); d,_=s.dec(s.o(y)); a=s.q(d)@h.transpose(1,2); a=a.masked_fill((x==0)[:,None],-1e9).softmax(-1)
        return s.out(torch.tanh(s.mix(torch.cat([d,a@h],-1))))
m=M(); n=sum(p.numel() for p in m.parameters()); print('params',n,flush=True)
def batch(b):
    L=max(len(w) for w,_ in b); K=max(len(v) for _,v in b)+1
    x=torch.zeros(len(b),L,dtype=torch.long); y=torch.zeros(len(b),K,dtype=torch.long)
    for i,(w,v) in enumerate(b):
        x[i,:len(w)]=torch.tensor([ic[c] for c in w]); y[i,:len(v)+1]=torch.tensor([oc[c] for c in v]+[1])
    return x,torch.cat([torch.ones(len(b),1,dtype=torch.long),y[:,:-1]],1),y
P.sort(key=lambda p:(len(p[0]),len(p[1]))); B=[batch(P[i:i+384]) for i in range(0,len(P),384)]
opt=torch.optim.AdamW(m.parameters(),4e-3,weight_decay=0); t0=time.time(); T=mins*60; ce=nn.CrossEntropyLoss(ignore_index=0,reduction='sum'); ep=0
def ev():
    m.eval(); bits=0; ok=0; N=0
    with torch.no_grad():
        for x,yi,y in B:
            z=m(x,yi); bits+=ce(z.flatten(0,1),y.flatten()).item()/math.log(2); ok+=(((z.argmax(-1)==y)|(y==0)).all(1)).sum().item(); N+=len(x)
    m.train(); print(f'{time.time()-t0:.0f}s ep {ep} | corrections {bits/8/1000:.0f} KB ({bits/N:.2f} bits/word) | words fully predicted {ok/N:.1%} | model {n/1000:.0f} KB at 8 bit',flush=True)
while time.time()-t0<T:
    random.shuffle(B); ep+=1
    for x,yi,y in B:
        f=min(1,(time.time()-t0)/T); 
        for g in opt.param_groups: g['lr']=4e-3*(1-f)**1.2+3e-5
        z=m(x,yi); l=ce(z.flatten(0,1),y.flatten())/(y>0).sum(); opt.zero_grad(); l.backward(); nn.utils.clip_grad_norm_(m.parameters(),1.); opt.step()
    if ep%3==0: ev()
ev(); torch.save(m.state_dict(),f'build/tiny/g2p_{which}_{H}.pt')
