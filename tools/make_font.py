"""Builds assets/fonts/OxideUI.ttf: a small pixel font in the style of Minecraft's.

Run:  python tools/make_font.py        (needs:  pip install fonttools)

It is a stand-in drawn from a classic 5x7 pixel table with proportional spacing.
To use a different font, just replace assets/fonts/OxideUI.ttf with your own TTF (same name)
and rebuild; nothing else needs to change.
"""
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
import os

# 5 columns per glyph, one byte per column, bit0 = top row (rows 0..6).
F = {
' ':'00 00 00 00 00','!':'00 00 5F 00 00','"':'00 07 00 07 00','#':'14 7F 14 7F 14','$':'24 2A 7F 2A 12',
'%':'23 13 08 64 62','&':'36 49 55 22 50',"'":'00 05 03 00 00','(':'00 1C 22 41 00',')':'00 41 22 1C 00',
'*':'14 08 3E 08 14','+':'08 08 3E 08 08',',':'00 50 30 00 00','-':'08 08 08 08 08','.':'00 60 60 00 00',
'/':'20 10 08 04 02','0':'3E 51 49 45 3E','1':'00 42 7F 40 00','2':'42 61 51 49 46','3':'21 41 45 4B 31',
'4':'18 14 12 7F 10','5':'27 45 45 45 39','6':'3C 4A 49 49 30','7':'01 71 09 05 03','8':'36 49 49 49 36',
'9':'06 49 49 29 1E',':':'00 36 36 00 00',';':'00 56 36 00 00','<':'08 14 22 41 00','=':'14 14 14 14 14',
'>':'00 41 22 14 08','?':'02 01 51 09 06','@':'32 49 79 41 3E','A':'7E 11 11 11 7E','B':'7F 49 49 49 36',
'C':'3E 41 41 41 22','D':'7F 41 41 22 1C','E':'7F 49 49 49 41','F':'7F 09 09 09 01','G':'3E 41 49 49 7A',
'H':'7F 08 08 08 7F','I':'00 41 7F 41 00','J':'20 40 41 3F 01','K':'7F 08 14 22 41','L':'7F 40 40 40 40',
'M':'7F 02 0C 02 7F','N':'7F 04 08 10 7F','O':'3E 41 41 41 3E','P':'7F 09 09 09 06','Q':'3E 41 51 21 5E',
'R':'7F 09 19 29 46','S':'46 49 49 49 31','T':'01 01 7F 01 01','U':'3F 40 40 40 3F','V':'1F 20 40 20 1F',
'W':'3F 40 38 40 3F','X':'63 14 08 14 63','Y':'07 08 70 08 07','Z':'61 51 49 45 43','[':'00 7F 41 41 00',
'\\':'02 04 08 10 20',']':'00 41 41 7F 00','^':'04 02 01 02 04','_':'40 40 40 40 40','`':'00 01 02 04 00',
'a':'20 54 54 54 78','b':'7F 48 44 44 38','c':'38 44 44 44 20','d':'38 44 44 48 7F','e':'38 54 54 54 18',
'f':'08 7E 09 01 02','h':'7F 08 04 04 78','i':'00 44 7D 40 00','k':'7F 10 28 44 00','l':'00 41 7F 40 00',
'm':'7C 04 18 04 78','n':'7C 08 04 04 78','o':'38 44 44 44 38','r':'7C 08 04 04 08','s':'48 54 54 54 20',
't':'04 3F 44 40 20','u':'3C 40 40 20 7C','v':'1C 20 40 20 1C','w':'3C 40 30 40 3C','x':'44 28 10 28 44',
'z':'44 64 54 4C 44','{':'00 08 36 41 00','|':'00 00 7F 00 00','}':'00 41 36 08 00','~':'08 08 2A 1C 08',
'\u2026':'40 00 40 00 40','\u00b7':'00 00 08 00 00','\u2013':'08 08 08 08 08','\u2014':'08 08 08 08 08',
'\u2019':'00 05 03 00 00','\u00d7':'44 28 10 28 44',
}

# 9 rows (0..6 above the baseline, 7..8 descender). '#' = filled.
D = {
'g': ['.....','.....','.###.','#...#','#...#','#...#','.####','....#','.###.'],
'j': ['..#','...','...','..#','..#','..#','..#','..#','##.'],
'p': ['.....','.....','####.','#...#','#...#','#...#','####.','#....','#....'],
'q': ['.....','.....','.####','#...#','#...#','#...#','.####','....#','....#'],
'y': ['.....','.....','#...#','#...#','#...#','#...#','.####','....#','.###.'],
}
# j needs a dot above the stem
D['j'][0] = '..#'; D['j'][1] = '...'

def rows_from_hex(hexs):
    cols = [int(h, 16) for h in hexs.split()]
    rows = [[(cols[x] >> y) & 1 for x in range(5)] for y in range(7)]
    return rows + [[0]*5, [0]*5]

glyphs = {c: rows_from_hex(h) for c, h in F.items()}
for c, pat in D.items():
    glyphs[c] = [[1 if ch == '#' else 0 for ch in row] for row in pat]

P, UPM, ASC, DESC = 100, 800, 800, -200

def draw(rows):
    width = max(len(r) for r in rows)
    used = [x for x in range(width) if any(x < len(r) and r[x] for r in rows)]
    if not used:
        return None, 3 * P
    x0, x1 = min(used), max(used)
    pen = TTGlyphPen(None)
    for y, r in enumerate(rows):
        x = x0
        while x <= x1:
            if x < len(r) and r[x]:
                s = x
                while x <= x1 and x < len(r) and r[x]:
                    x += 1
                left, right = (s - x0) * P, (x - x0) * P
                top, bot = (7 - y) * P, (6 - y) * P
                pen.moveTo((left, bot)); pen.lineTo((left, top)); pen.lineTo((right, top)); pen.lineTo((right, bot)); pen.closePath()
            else:
                x += 1
    return pen.glyph(), (x1 - x0 + 2) * P

names = {c: f'u{ord(c):04X}' for c in glyphs}
fb = FontBuilder(UPM, isTTF=True)
fb.setupGlyphOrder(['.notdef'] + list(names.values()))
fb.setupCharacterMap({ord(c): n for c, n in names.items()})
gl, hm = {}, {}
nd = TTGlyphPen(None)
nd.moveTo((0, 0)); nd.lineTo((0, 700)); nd.lineTo((500, 700)); nd.lineTo((500, 0)); nd.closePath()
nd.moveTo((100, 100)); nd.lineTo((400, 100)); nd.lineTo((400, 600)); nd.lineTo((100, 600)); nd.closePath()
gl['.notdef'] = nd.glyph(); hm['.notdef'] = (600, 0)
for c, rows in glyphs.items():
    g, adv = draw(rows)
    gl[names[c]] = g if g is not None else TTGlyphPen(None).glyph()
    hm[names[c]] = (adv, 0)
fb.setupGlyf(gl)
fb.setupHorizontalMetrics(hm)
fb.setupHorizontalHeader(ascent=ASC, descent=DESC)
fb.setupNameTable({'familyName': 'Oxide UI', 'styleName': 'Regular', 'uniqueFontIdentifier': 'OxideUI-Regular',
                   'fullName': 'Oxide UI Regular', 'psName': 'OxideUI-Regular', 'version': 'Version 1.0'})
fb.setupOS2(sTypoAscender=ASC, sTypoDescender=DESC, usWinAscent=ASC, usWinDescent=-DESC, sxHeight=500, sCapHeight=700)
fb.setupPost()
out = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'assets', 'fonts', 'OxideUI.ttf')
fb.save(out)
print('saved', os.path.normpath(out))
