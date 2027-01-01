import sys,heapq,collections,math
TAG=[("DEFAULT=","\x01"),("NOUN=","\x02"),("VERB=","\x03"),("ADJ=","\x04"),("ADV=","\x05"),("DT=","\x06"),("VBD=","\x07"),("VBN=","\x08"),("VBP=","\x0e"),("None=","\x0b"),("eɪ","A"),("aɪ","I"),("aʊ","W"),("oʊ","O"),("ɔɪ","Y"),("tʃ","ʧ"),("dʒ","ʤ"),("əʊ","Q")]
def load(f):
    d={}
    for l in open(f,encoding='utf-8'):
        k,v=l.rstrip('\n').split('\t')
        for a,b in TAG: v=v.replace(a,b)
        d[k[1:]+'\x01' if k[0]=='<' else k]=v
    return d
def huff(c):
    if len(c)==1: return {next(iter(c)):0}
    h=[(n,i,(s,)) for i,(s,n) in enumerate(c.items())]; heapq.heapify(h); L=collections.Counter(); i=len(h)
    while len(h)>1:
        a=heapq.heappop(h); b=heapq.heappop(h)
        for s in a[2]+b[2]: L[s]+=1
        heapq.heappush(h,(a[0]+b[0],i,a[2]+b[2])); i+=1
    return L
def cost(T,nsym=100):  # T: list of counters dict ctx->Counter, from longest context to shortest; ctx of level k+1 = f(ctx)
    bits=0; tab=0; n=0
    for lev,(C,up) in enumerate(T):
        nx=T[lev+1][0] if lev+1<len(T) else None
        for x,c in C.items():
            if not c: continue
            L=huff(c); own=sum(c[s]*L[s] for s in c); tb=18+len(c)*(6+3)
            if nx is not None:
                tot=sum(c.values()); par=PAR[id(T)][lev+1].get(up(x)); est=sum(c[s]*-math.log2(par[s]/par['T']) for s in c)*1.03
                if own+tb>=est: nx.setdefault(up(x),collections.Counter()).update(c); continue
            bits+=own; tab+=tb; n+=1
    return bits/8,tab/8,n
PAR={}
def prep(T):
    P=[{} for _ in T]
    for x,c in T[0][0].items():
        y=x
        for k in range(1,len(T)):
            y=T[k-1][1](y); d=P[k].setdefault(y,collections.Counter()); d.update(c); d['T']+=sum(c.values())
    PAR[id(T)]=P
VOW=set('aAIOWYQiuɑæəʌɔɛɜɪᵻʊᵊɐɒeo'); STR='ˈˌ'
def run(files,block):
    D=[load(f) for f in files]; K=sorted(set().union(*D)); cut=lambda x:x[:-1]
    import itertools
    lcp=collections.Counter(); key=[({},lambda x:x[1:]),({},lambda x:x[1:]),({},None)]; val=[[({},cut),({},cut),({},cut),({},cut),({},None)] for _ in D]; pres={}; pm=0
    AL=collections.defaultdict(lambda:-5.0)
    for it in range(4):
        N=collections.defaultdict(collections.Counter)
        for w,v in itertools.islice(D[0].items(),0,None,4):
            i=0; m=len(v)
            for j,s in enumerate(v):
                if s in STR or s=='|' : continue
                i=min(len(w)-1,j*len(w)//m) if not it else max(range(i,min(i+4,len(w))),key=lambda q:AL[s,w[q]]-.9*(q-i)); N[s][w[i]]+=1
        for s,c in N.items():
            t=sum(c.values())
            for l in map(chr,range(1,256)): AL[s,l]=math.log((c[l]+.5)/(t+15))
    prev=''
    for q,w in enumerate(K):
        n=0
        if q%block:
            while n<min(len(w),len(prev)) and w[n]==prev[n]: n+=1
            lcp[n]+=1
        for k in range(n,len(w)+1):
            ch=w[k] if k<len(w) else ''; cx=(w[k-3] if k>2 else '',w[k-2] if k>1 else '',w[k-1] if k else ''); key[0][0].setdefault(cx,collections.Counter())[ch]+=1
        prev=w; m=sum((w in d)<<i for i,d in enumerate(D)); pres.setdefault(pm,collections.Counter())[m]+=1; pm=m
        for i,d in enumerate(D):
            v=d.get(w)
            if v is None: continue
            A=next((D[e][w] for e in range(i-1,-1,-1) if w in D[e]),None); r=0; ok=0; p=0; p1=''; L=lambda z:w[z] if 0<=z<len(w) else ''
            for s in itertools.chain(v,('',)):
                if A is not None:
                    a=A[r] if r<len(A) else ''; cx=('r',a,A[r+1] if r+1<len(A) else '',min(ok,2),L(p+1))
                else: cx=('l',L(p),L(p+1),p1,L(p+2))
                val[i][0][0].setdefault(cx,collections.Counter())[s]+=1
                if not s: break
                if A is not None:
                    if a==s: r+=1; ok+=1
                    elif s in STR: ok=0
                    elif a and a in STR and r+1<len(A) and A[r+1]==s: r+=2; ok=0
                    else:
                        g=next((k for k in (1,2) if r+k<len(A) and A[r+k]==s),None); r+= g+1 if g else (1 if (s in VOW)==(a in VOW) else 0); ok=0
                if s=='|': p=r=0
                elif s not in STR and p<len(w): p=max(range(p,min(p+4,len(w))),key=lambda q:AL[s,w[q]]-.9*(q-p))
                p1=s
    L=huff(lcp); tot=[sum(lcp[s]*L[s] for s in lcp)/8]; names=['shared starts']
    prep(key); b=cost(key); tot.append(b[0]+b[1]); names.append(f'letters (tables {b[1]/1e3:.0f}k)')
    if len(D)>1: tot.append(sum(sum(c[s]*huff(c)[s] for s in c) for c in pres.values())/8); names.append('which')
    for i in range(len(D)): prep(val[i]); b=cost(val[i]); tot.append(b[0]+b[1]); names.append(f'sounds{i} (tables {b[1]/1e3:.0f}k, {b[2]})')
    tot.append(len(K)/block*5+4000); names.append('index')
    print(files,'block',block,'TOTAL',round(sum(tot)),[f'{n} {t/1e3:.0f}k' for n,t in zip(names,tot)],flush=True)
run(sys.argv[2:],int(sys.argv[1]))
