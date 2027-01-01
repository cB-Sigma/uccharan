#include <bits/stdc++.h>
using namespace std; typedef uint32_t u32; typedef uint64_t u64; typedef uint8_t u8; typedef uint16_t u16;
static inline float squash(float x){return 1/(1+expf(-x));} 
static float ST[4096]; static struct I{I(){for(int i=0;i<4096;i++){float p=(i+.5f)/4096;ST[i]=logf(p/(1-p));}}}I_;
struct Coder{ bool enc; vector<u8> b; size_t at=0; u32 lo=0,hi=~0u,x=0; Coder(bool e):enc(e){} void start(){for(int i=0;i<4;i++)x=x<<8|get();} u8 get(){return at<b.size()?b[at++]:0;}
 int bit(int y,u32 p){ u32 m=lo+(u32)(((u64)(hi-lo)*p)>>16); if(!enc) y=x<=m; if(y)hi=m; else lo=m+1; while(!((lo^hi)>>24)){ if(enc)b.push_back(hi>>24); else x=x<<8|get(); lo<<=8; hi=hi<<8|255;} return y;} void flush(){for(int i=0;i<4;i++){b.push_back(hi>>24);hi<<=8;}} };
extern int TB;
struct Model{ int n; vector<vector<u32>> t; vector<float> w; int sel; float lr; Coder&c; double bits=0; vector<u32> idx; vector<float> in; vector<u32> apm;
 Model(Coder&c,int n,int sel,float lr=.02f):n(n),t(n,vector<u32>(1<<TB,0x80000000u)),w((size_t)sel*2*n,0),sel(sel),lr(lr),c(c),idx(n),in(2*n){ for(size_t i=0;i<w.size();i++)w[i]=(i%(2*n))<(size_t)n?.3f:0.f; }
 vector<int> act; void use(const char*e){ if(const char*v=getenv(e)){ istringstream q(v); int x; while(q>>x)act.push_back(x); n=act.size(); w.assign((size_t)sel*2*n,0); for(size_t i=0;i<w.size();i++)w[i]=(i%(2*n))<(size_t)n?(n<3?.8f:.3f):0.f; } }
 int code(int s,int nb,const u32*c0,int ms){ u32 cb[24]; const u32*cx=c0; if(!act.empty()){for(int i=0;i<n;i++)cb[i]=c0[act[i]-1];cx=cb;} int node=1; for(int k=nb-1;k>=0;k--){ int y=(s>>k)&1; float*W=&w[(size_t)ms*2*n]; float d=0; for(int i=0;i<n;i++){ u32 h=(cx[i]+node*0x9E3779B1u)*0x2545F491u; h^=h>>15; h*=0x85EBCA6Bu; idx[i]=h>>(32-TB); u32 v=t[i][idx[i]]; float st=ST[v>>20]; int cnt=v&1023; in[i]=cnt?st:0; in[n+i]=cnt?st*min(cnt,30)*(1/15.f):0; d+=W[i]*in[i]+W[n+i]*in[n+i]; }
   d=max(-11.f,min(11.f,d)); float p=squash(d); u32 P=min(65535-16,max(16,(int)(p*65536))); y=c.bit(y,P); bits-=log2((y?P:65536-P)/65536.0); float e=(y-p)*lr; for(int i=0;i<2*n;i++)W[i]+=e*in[i];
   for(int i=0;i<n;i++){ u32&v=t[i][idx[i]]; u32 cnt=v&1023; int pv=v>>10; int tg=y?(1<<22)-1:0; pv+=(int)((tg-pv)/(cnt+1.6f)); pv=max(1,min((1<<22)-1,pv)); if(cnt<LIM)cnt++; v=(u32)pv<<10|cnt; } node=node*2+y; } return node-(1<<nb); }
 static const u32 LIM=255; };
static inline u32 H(u32 a){return a*0x9E3779B1u;} template<class...T> static inline u32 H(u32 a,T...r){u32 h=H((u32)r...); return (a+0x1234567u+h*31)*0x85EBCA6Bu^(h>>13);}
static vector<u32> u32s(const string&s){vector<u32>o;for(size_t i=0;i<s.size();){u8 c=s[i];int l=c<128?1:c<224?2:c<240?3:4;u32 v=l==1?c:c&(255>>(l+1));for(int k=1;k<l;k++)v=v<<6|(s[i+k]&63);o.push_back(v);i+=l;}return o;}
