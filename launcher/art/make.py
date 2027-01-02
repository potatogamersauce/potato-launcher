# Makes every picture of Potato from icon.ico and cover.webp. Run in lab/codex.
from PIL import Image, ImageFilter, ImageEnhance
import shutil, zlib, sys
A='potato-launcher/art/'; icon=Image.open(A+'icon.ico'); icon.size=(256,256); icon=icon.convert('RGBA'); cover=Image.open(A+'cover.webp').convert('RGB')
for p in ('apps/larp/potato.ico','potato-launcher/potato.ico','native/crates/potato-pc/src/system/potato.ico'): shutil.copyfile(A+'icon.ico',p)
icon.save('potato-launcher/potato.png',optimize=True)
open('crates/larp-gpu/assets/potato-128.rgba','wb').write(icon.resize((128,128),Image.LANCZOS).tobytes())
def crop(w,h,top):
    k=w/cover.width; c=cover.resize((w,round(cover.height*k)),Image.LANCZOS); y=round((c.height-h)*top); return c.crop((0,y,w,y+h))
def right(w,h,wide,top,dark):
    """The cover at the right, its left side carried on softly for the words."""
    k=wide/cover.width; c=cover.resize((wide,round(cover.height*k)),Image.LANCZOS); y=round((c.height-h)*top); c=c.crop((0,y,wide,y+h)); x=w-wide
    o=Image.new('RGB',(w,h)); side=c.crop((0,0,x,h)).transpose(Image.FLIP_LEFT_RIGHT); o.paste(side,(0,0)); o.paste(c,(x,0)); soft=o.filter(ImageFilter.GaussianBlur(38))
    m=Image.linear_gradient('L').rotate(90).resize((w,h)); m=m.point([0 if False else max(0,min(255,int((i-52)*3.2))) for i in range(256)]); 
    if m.getpixel((0,0))>m.getpixel((w-1,0)): m=m.transpose(Image.FLIP_LEFT_RIGHT)
    o=Image.composite(o,soft,m); d=ImageEnhance.Brightness(o).enhance(dark); return Image.composite(o,d,m)
right(1800,620,1330,.10,.38).save('potato-launcher/dusk.jpg',quality=90)
cover.resize((1920,1080),Image.LANCZOS).save('potato-launcher/art/cover.png',optimize=True)
crop(1800,640,.08).save('potato-launcher/art/banner.png',optimize=True)
crop(1280,455,.08).save('potato-launcher/setup/pictures/banner.jpg',quality=92)
open('crates/larp-gpu/assets/dusk-1040x448.rgb','wb').write(right(1040,448,800,.06,.38).tobytes())
l=Image.new('RGBA',(320,156)); l.paste(icon.resize((156,156),Image.LANCZOS),(82,0)); open('native/vendor-potato/crates/larp-gpu/src/overlay/potato_logo.rgba.zlib','wb').write(zlib.compress(l.tobytes(),9))
