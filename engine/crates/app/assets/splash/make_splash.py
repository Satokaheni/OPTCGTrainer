import json, math
W,H=680,425  # the sketch's frame; the file is drawn at 1600x1000
s=7
def r():
    global s; s=(s*16807)%2147483647; return s/2147483647
el=[]; lights=[]; pages=[]
def add(t): el.append(t)
add('<rect width="680" height="425" fill="#0B1430"/>')
for y,c in [(70,"#131F45"),(130,"#23305E"),(185,"#443F70"),(228,"#7A5477"),(262,"#B86F70"),(288,"#E79A6A")]:
    add(f'<rect y="{y}" width="680" height="{425-y}" fill="{c}"/>')
add('<circle cx="560" cy="306" r="30" fill="#FBD58E"/>')
for i in range(60): add(f'<circle cx="{r()*680:.1f}" cy="{r()*170:.1f}" r="{0.4+r()*0.9:.1f}" fill="#F3E9CF"/>')
add('<rect y="306" width="680" height="119" fill="#1B2A52"/>')
for i in range(34):
    y=312+r()*106; n=560-((y-306)*0.5); sun=r()<.5; w=14+r()*46; x=(n-w/2+(r()-.5)*50) if sun else r()*640; r()
    add(f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="1.6" rx=".8" fill="{"#F0B27A" if sun else "#3A4C82"}" opacity="0.5"/>')
add('<path d="M96 338 Q150 306 232 304 Q300 290 340 290 Q392 290 452 304 Q536 306 586 338 Q520 352 340 354 Q160 352 96 338Z" fill="#1C3A35"/>')
add('<path d="M140 332 Q220 308 340 304 Q462 308 542 332 Q460 342 340 343 Q220 342 140 332Z" fill="#2A5244"/>')
def blob(cx,cy,rx,ry,n,lo,hi,fill):
    for i in range(n):
        a=r()*6.283; d=math.sqrt(r()); add(f'<circle cx="{cx+math.cos(a)*rx*d:.1f}" cy="{cy+math.sin(a)*ry*d:.1f}" r="{lo+r()*(hi-lo):.1f}" fill="{fill}"/>')
blob(340,140,178,56,60,22,36,'#16332F')
add('<path d="M246 332 Q288 318 294 276 Q300 226 282 178 L306 172 Q320 196 330 160 L352 160 Q360 198 378 170 L400 178 Q380 228 386 276 Q392 318 436 332 Q398 326 380 338 Q360 328 341 340 Q320 328 302 338 Q284 326 246 332Z" fill="#5B3A2C"/>')
add('<path d="M362 166 Q366 198 378 170 L400 178 Q380 228 386 276 Q392 318 436 332 Q398 326 380 338 Q370 331 360 333 Q372 280 362 166Z" fill="#432A24"/>')
add('<path d="M306 300 Q300 240 312 196" fill="none" stroke="#754E39" stroke-width="2"/><path d="M322 296 Q318 240 326 190" fill="none" stroke="#754E39" stroke-width="1.5"/>')
blob(340,122,168,50,64,16,28,'#1F4A3C'); blob(318,104,140,40,60,11,21,'#2F6A4C')
add('<path d="M326 334 L326 312 Q340 296 354 312 L354 334Z" fill="#2B1A18"/>')
def window(x,y,w,h,kind):
    # the dark pane in the picture; the app draws the light over it
    add(f'<path d="M{x-w/2} {y+h/2} L{x-w/2} {y-h/2+w/2} Q{x} {y-h/2-w*0.15} {x+w/2} {y-h/2+w/2} L{x+w/2} {y+h/2}Z" fill="#3A2A22"/>')
    lights.append({"x":round(x/W,5),"y":round(y/H,5),"w":round(w/W,5),"h":round(h/H,5),"kind":kind})
window(340,323,20,22,"door")
add('<path d="M318 340 L362 340 L368 346 L312 346Z" fill="#8A6A55"/>')
def house(x,y,w,h,c,roof):
    add(f'<rect x="{x}" y="{y-h}" width="{w}" height="{h}" fill="{c}"/><path d="M{x-3} {y-h} L{x+w/2} {y-h-9} L{x+w+3} {y-h}Z" fill="{roof}"/>')
    window(x+w/2,y-h+6.5,4,5,"town")
for i,h in enumerate([(160,331,16,12),(184,327,14,14),(206,330,18,11),(228,324,13,13),(450,325,14,13),(472,329,18,12),(498,328,14,14),(518,332,15,10)]):
    house(*h,'#C9A98A' if i%2 else '#B8957C','#8C4A44' if i%2 else '#5A4A72')
for x,y in [(304,286),(316,268),(364,280),(374,262),(308,248),(334,284),(348,262),(326,244),(362,238),(318,222),(344,222),(370,216),(332,202),(300,206)]:
    window(x,y,7,12,"trunk")
blob(300,90,108,30,44,7,14,'#4C8A57'); blob(282,80,78,20,26,4,8,'#7DAF66'); blob(470,108,34,14,14,5,9,'#3C7850')
for x,y in [(230,132),(262,152),(206,154),(420,150),(452,134),(398,126),(478,156),(340,142),(300,122),(372,108)]:
    add(f'<rect x="{x-9}" y="{y+5}" width="18" height="2.5" fill="#8A6A55"/>'); window(x,y,10,13,"balcony")
for x,y in [(112,196),(146,232),(540,172),(572,214),(508,240),(86,150),(610,140),(176,262)]:
    pages.append({"x":round(x/W,5),"y":round(y/H,5),"w":round(20/W,5)})
svg=f'<svg xmlns="http://www.w3.org/2000/svg" width="3200" height="3200" viewBox="0 -127.5 680 680">'+''.join(el)+'</svg>'
open('splash.svg','w').write(svg)
json.dump({"picture":"splash.png","frame":[16,10],"light_color":"#FFCB6B","lights":lights,"pages":pages,"page_color":"#F5E9CC","words":"Click to continue"},open('lights.json','w'),indent=1)
print(len(lights),'lights,',len(pages),'pages')
