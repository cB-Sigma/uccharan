# Honest check: write the corrections with a real arithmetic coder, then rebuild the words from letters + model + corrections only.
import torch,sys,random,re
src=open('tools/tiny/predict.py').read(); which,H=sys.argv[1],sys.argv[2]; sys.argv=['x',which,H,'0']
exec(src[:src.index("opt=torch")]); m.load_state_dict(torch.load(f'build/tiny/g2p_{which}_{H}.pt')); m.eval()
random.seed(7); W=random.sample(P,int(sys.argv[4]) if len(sys.argv)>4 else 400); inv={i:c for c,i in oc.items()}; TOT=1<<16
def freqs(z):
    f=(z.softmax(-1)*(TOT-O)).long()+1; f[-1]+=0; f[f.argmax()]+=TOT-int(f.sum()); return f.tolist()
def step(w,ys):
    x=torch.tensor([[ic[c] for c in w]]); 
    with torch.no_grad(): return freqs(m(x,torch.tensor([[1]+ys]))[0,-1])
low,rng=0,1; nb=0
from fractions import Fraction
bits=0; good=0
for w,v in W:
    lo,wd=0,1; den=1; ys=[]
    for t in [oc[c] for c in v]+[1]:
        f=step(w,ys); a=sum(f[:t]); lo=lo*TOT+wd*a; wd*=f[t]; den*=TOT; ys.append(t)
    k=0
    while True: # shortest code inside the interval
        c=-(-lo*(1<<k)//den)
        if (c+1)*den<=(lo+wd)*(1<<k): break
        k+=1
    bits+=k
    ys=[]; lo,wd,den=0,1,1
    while not ys or ys[-1]!=1: # decode from (c,k) alone
        f=step(w,ys); s=0
        for t,q in enumerate(f):
            L=lo*TOT+wd*s; 
            if c*den*TOT>=L*(1<<k) and c*den*TOT<(L+wd*q)*(1<<k): break
            s+=q
        lo=lo*TOT+wd*s; wd*=q; den*=TOT; ys.append(t)
    good+=''.join(inv[i] for i in ys[:-1])==v
print(which,'words',len(W),'rebuilt exactly',good,'| real corrections',round(bits/len(W),2),'bits/word =>',round(bits/len(W)*len(P)/8000),'KB for all')
