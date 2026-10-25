rows=[list(map(int,l.split())) for l in open('C:/Temp/sprites.txt') if l.strip()]
official=[(r[0],r[1],r[2],r[3],r[4],r[5]) for r in rows]
sizes=[(r[4],r[5]) for r in rows]
class R:
    __slots__=('x','y','w','h')
    def __init__(s,x,y,w,h): s.x,s.y,s.w,s.h=x,y,w,h
def pack(W,H,heur):
    free=[R(0,0,W,H)]
    out=[]
    for (w,h) in sizes:
        pw,ph=w+2,h+2
        best=None
        for f in free:
            for rot,(rw,rh) in ((False,(pw,ph)),(True,(ph,pw))):
                if rw<=f.w and rh<=f.h:
                    lw,lh=f.w-rw,f.h-rh
                    if heur=='bssf': sc=(min(lw,lh),max(lw,lh))
                    elif heur=='baf': sc=(f.w*f.h-rw*rh,min(lw,lh))
                    elif heur=='blsf': sc=(max(lw,lh),min(lw,lh))
                    elif heur=='bafm': sc=(f.w*f.h-rw*rh,max(lw,lh))
                    if best is None or sc<best[0]: best=(sc,f,rot,rw,rh)
        if best is None: out.append(None); continue
        _,f,rot,rw,rh=best
        x,y=f.x,f.y
        out.append((x+1,y+1,w,h,rot))
        split=[]
        for o in free:
            if o is f: continue
            if not (o.x < x+rw and o.x+o.w > x and o.y < y+rh and o.y+o.h > y): split.append(o)
            else:
                if o.x < x+rw: split.append(R(o.x,o.y,x+rw-o.x,o.h))
                if o.x+o.w > x+rw: split.append(R(x+rw,o.y,o.x+o.w-(x+rw),o.h))
                if o.y < y+rh: split.append(R(o.x,o.y,o.w,y+rh-o.y))
                if o.y+o.h > y+rh: split.append(R(o.x,y+rh,o.w,o.y+o.h-(y+rh)))
        if rw<f.w: split.append(R(x+rw,y,f.w-rw,f.h))
        if rh<f.h: split.append(R(x,y+rh,f.w,f.h-rh))
        pr=[]
        for i,a in enumerate(split):
            if not any(i!=j and a.x>=b.x and a.y>=b.y and a.x+a.w<=b.x+b.w and a.y+a.h<=b.y+b.h for j,b in enumerate(split)):
                pr.append(a)
        free=pr
    return out
def match(out):
    m=0
    for i,o in enumerate(out):
        if o is None: break
        x,y,w,h,rot=o; ox,oy,ow,oh,_,_=official[i]
        ok = x==ox and y==oy and ((not rot and w==ow and h==oh) or (rot and h==ow and w==oh))
        if ok: m+=1
        else:
            print(f'  [{i}] ours {o} official {(ox,oy,ow,oh)} rot_ok? {rot}'); break
    return m
for h in ['bssf','baf','blsf','bafm']:
    out=pack(1022,510,h); print(h,'match',match(out),'/',len(out))
# 用法：先用 fgui-publish 的 atlas 示例导出 C:/Temp/sprites.txt
# （每行：官方 rect x,y,w,h, 原始 width,height），再运行本脚本比较装箱结果。
# 当前结论：bin=1022x510、每项 pack(w+2,h+2)、落点 +1（1px 边距 + 2px 间距）；
# BestAreaFit 前 5 个 sprite 与官方一致，第 6 个开始受启发式/排序影响。
