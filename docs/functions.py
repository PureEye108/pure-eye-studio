import html
Y,P,N='Yes','Partly','Not yet'
rows=[('Choose photos (step 2)',[
('Bird close up in every photo, sharp or blurred','?','?','?','?',Y,'AI inside the program'),
('Series found by time, best photo of each suggested','?','?','?','?',Y,'')]),
('Detail editing like Photoshop (step 4)',[
('Full editor with menus, tools, layers, masks, 16 bit','?','?','?','?',Y,'Built in, from the open code of PhotoCraft'),
('Adjustment layers: levels, curves, hue ...','?','?','?','?',Y,'They stay in the .psd'),
('Healing, stamp, brush, eraser, lighter, darker, blur, sharpen','?','?','?','?',Y,''),
('Selection: box, oval, lasso, magic wand, AI subject and sky','?','?','?','?',Y,''),
('Text, gradient, fill, size and turn, crop, filters','?','?','?','?',Y,''),
('Recipes: dodge and burn, skin or feather detail apart, sharpen the bird','?','?','?','?',Y,''),
('Photoshop file (.psd) with layers','?','?','?','?',Y,'Read and write; not yet tried with Photoshop itself'),
('AI adds or paints new things','?','?','?','?',N,'')]),
('Open and organise',[
('Open RAW: NEF (High Efficiency too), CR2, CR3, ARW, RAF, DNG and more',Y,Y,Y,'?',Y,'Tested with 7 Z 9 High Efficiency NEF. Other brands use the same reader, not tested'),
('Open JPEG, PNG, TIFF, WebP, HEIC',P,Y,Y,'?',Y,''),
('Film strip, stars, filter, sorting',Y,Y,Y,'?',Y,''),
('Several versions of one photo',N,Y,Y,'?',Y,''),
('Photo is never changed (small file beside it)',Y,Y,Y,'?',Y,'name.NEF.develop'),
('Quick view of large folders, compare, slide show',P,Y,Y,'?',Y,'From Pure View with Ai'),
('Import from card, keywords, folders, focus check, map, films, bird names',P,P,P,'?',Y,'From Pure View with Ai'),
('Shooting with the camera on a cable',N,Y,P,'?',N,'')]),
('Light and colour',[
('Exposure, contrast, highlights, shadows, whites, blacks',Y,Y,Y,'?',Y,''),
('White balance: temperature, tint, pick grey, automatic',Y,Y,Y,'?',Y,''),
('Look of the camera (Nikon Picture Control and others)',Y,P,Y,'?',Y,'Learned from the camera picture in each file'),
('Curves: all, red, green, blue, four tone bars',Y,Y,Y,'?',Y,''),
('8 single colours: hue, saturation, brightness',Y,Y,Y,'?',Y,''),
('Colour wheels for shadows, middle, highlights',Y,Y,Y,'?',Y,''),
('Texture, clarity, dehaze, vibrance',Y,Y,Y,'?',Y,''),
('Black and white with colour mix',P,Y,Y,'?',Y,''),
('Calibration: red, green, blue, tint of the shadows',N,Y,Y,'?',Y,'New, after PhotoCraft'),
('Every part of the panel: open, close, reset, look without it',N,P,P,'?',Y,'New, after PhotoCraft'),
('Colour tables (.cube): use and write',N,Y,Y,'?',Y,'Writing holds only light and colour, no masks'),
('Film styles',N,Y,Y,'?',Y,'50 styles in groups, drawn by feeling, not measured from real films')]),
('Detail, effects, lens',[
('Sharpness with edge control',Y,Y,Y,'?',Y,''),
('Noise reduction: brightness and colour',Y,Y,Y,'?',Y,'Classic method. New: keep contrast, colour detail, evenness'),
('AI noise reduction',N,Y,Y,Y,Y,'New: two networks, for the whole photo, only the background or only the subject'),
('Vignette (three kinds), grain, glow',P,Y,Y,'?',Y,''),
('Colour fringes: automatic and by hand',N,Y,Y,'?',Y,''),
('Bent lines and dark corners by hand',N,Y,Y,'?',Y,'No list of lenses yet, so not automatic'),
('AI enlarge 2x and 4x',N,Y,P,'?',Y,'New: one photo or many')]),
('Crop and shape',[
('Crop with shapes, thirds, turn, mirror',Y,Y,Y,'?',Y,''),
('Straighten: by hand, draw a line, find the horizon',P,Y,Y,'?',Y,''),
('Perspective',N,Y,Y,'?',Y,''),
('Liquify: push, larger, smaller, take back',N,Y,Y,'?',Y,'New')]),
('Change only one part (masks)',[
('Subject, background',Y,Y,Y,Y,Y,'AI inside the program'),
('Sky',Y,Y,P,'?',P,'Without AI: finds calm sky from the top edge, can miss or take too much'),
('Thing in a box',Y,Y,Y,Y,Y,''),
('Skin and eyes, smooth skin',Y,Y,P,Y,Y,''),
('Box, circle, gradient, brush',Y,Y,Y,'?',Y,''),
('By brightness, by colour',N,Y,Y,'?',Y,''),
('Add, subtract, overlap, reverse, follow edges',P,Y,Y,'?',Y,''),
('Mask from words',N,Y,N,'?',N,'')]),
('Repair',[
('Remove, heal, copy',N,Y,Y,Y,Y,'Takes pixels from another place in the photo'),
('Remove with AI',N,P,Y,Y,Y,'New: paints what could be behind it, on your computer'),
('AI adds or replaces things',N,P,N,N,N,'')]),
('People',[
('Spots away, wrinkles and body marks softer, texture stays','?','?','?','?',Y,'New: all faces or one'),
('Make-up: 22 looks, lips, cheeks, eyes, lashes, brows','?','?','?','?',Y,'New'),
('Shape of face and body','?','?','?','?',Y,'New: needs shoulders and hips in the photo for the body'),
('Creases in clothes softer','?','?','?','?',Y,'New: soft folds, not hard ones'),
('Skin colour of another photo','?','?','?','?',Y,'New')]),
('Light and weather',[
('Sun through leaves, window, blinds; backlight, dust, mist, snow ...','?','?','?','?',Y,'New: 12 kinds')]),
('AI and help',[
('Automatic light and colour',Y,Y,Y,'?',Y,'Measures the photo, looks at the bird first'),
('Chat in Vietnamese and English',Y,N,N,N,Y,'Simple wishes work without AI'),
('AI on your computer looks at the photo (Ollama)',Y,N,N,N,Y,'Quality depends on the model'),
('Installs the AI for you',N,N,N,N,Y,'One button; chooses a model that fits the computer'),
('Three looks to choose from',Y,N,N,'?',Y,''),
('Learn the look of another picture',Y,P,P,'?',Y,''),
('Night sky: longest time (NPF)',Y,N,N,'?',Y,'')]),
('Many photos and export',[
('Copy settings to many photos, choose which groups',Y,Y,Y,'?',Y,''),
('Settings of the photo before, back to as opened',N,Y,P,'?',Y,'New, after PhotoCraft'),
('Automatic for many photos',Y,P,P,'?',Y,''),
('JPEG 4:4:4, TIFF 16 bit, PNG, WebP',Y,Y,Y,'?',Y,''),
('AVIF, JPEG XL, HDR photos',N,Y,Y,'?',N,''),
('sRGB, Display P3, Adobe RGB',P,Y,Y,'?',Y,''),
('Name or logo on the photo, size limit',Y,Y,Y,'?',Y,''),
('Lightroom presets: read and write',Y,'?',P,'?',Y,'Similar, not the same'),
('Plug-in for Lightroom Classic',Y,N,N,'?',N,'')]),
('View',[
('One click on the photo: 100%, or what you choose','?','?','?','?',Y,''),
('Before and after: split, side by side, hold',P,Y,P,'?',Y,''),
('Histogram, waveform, parade, colour circle',P,Y,Y,'?',Y,''),
('Marks for too bright and too dark',Y,Y,Y,'?',Y,'Stripes in two directions, so also without seeing the colours'),
('Read colours at four places',N,Y,Y,'?',Y,'New, after PhotoCraft'),
('Undo, redo, list of steps',Y,Y,Y,'?',Y,'Up to 200 steps, still there when the photo is opened again'),
('Back to original: one click, with a question, can be undone','?','?','?','?',Y,'Ctrl+R; for one photo or many; the photo file is never changed'),
('Half size (50%) and all pixels (100%) in full screen','?','?','?','?',Y,'Keys H and A, or the buttons at the top right'),
('Information on the photo in full screen','?','?','?','?',Y,'Button Info (I)'),
('"Not sure: A or B?" for birds and animals, one click','?','?','?','?',Y,'When two names are close')]),
('Special',[
('Panorama, HDR and focus stacking',N,Y,P,'?',N,''),
('Background blur by depth',N,Y,N,'?',Y,'The branch at the bird stays sharp'),
('Cloud: pCloud, Google Drive, OneDrive, Dropbox, iCloud, MEGA, Box ...','?','?','?','?',Y,'Needs the free program of the cloud'),
('Memory card: scan first, mark what was copied, take out safely','?','?','?','?',Y,''),
('Status of birds and animals (Red List), link to eBird','?','?','?','?',Y,'Status from Wikidata'),
('Photo map, also offline',N,P,Y,'?',Y,'Step 5'),
('Play videos, also RAW videos',N,'?',N,'?',Y,'Watch only, no cutting'),
('Sync between phone and computer',N,N,N,Y,N,''),
('Uses the graphics card',P,Y,Y,'?',P,'AI and the full editor; the RAW panel runs on the processor')])]
col={Y:'y',P:'p',N:'n','?':'q'}; sign={Y:'✓',P:'◐',N:'–','?':'?'}
o=['<!doctype html><meta charset="utf-8"><title>Functions of the four apps and of Pure Eye Studio</title><style>body{font:16px/1.5 "Segoe UI",sans-serif;max-width:1180px;margin:32px auto;padding:0 20px;color:#1d1f23;background:#fff}h1{font-size:28px;margin-bottom:4px}table{border-collapse:collapse;width:100%}th,td{border-bottom:1px solid #dfe2e6;padding:7px 9px;text-align:center;vertical-align:top}th{position:sticky;top:0;background:#fff;font-size:14px}td:first-child,th:first-child,td:last-child,th:last-child{text-align:left}td:last-child{font-size:14px;color:#4b5058}tr.g td{background:#eef4f4;font-weight:600;text-align:left}.y{color:#0b6e6e;font-weight:700}.p{color:#8a5a00}.n,.q{color:#8b9098}.me{background:#f4faf9}</style><h1>Functions of the apps, and what your own app has</h1><p>31 December 2026. ✓ yes &nbsp; ◐ partly &nbsp; – no, or not on the list &nbsp; ? the maker does not say. The four other columns come from the makers’ own pages and manuals; I did not install those apps.</p><table><tr><th>Function<th>RAW and raw Studio<th>RapidRAW<th>darktable<th>DarkRoom<th class="me">Pure Eye Studio 1.6<th>Note']
c=[0,0,0]
for g,l in rows:
    o.append(f'<tr class="g"><td colspan="7">{g}')
    for r in l:
        o.append('<tr><td>'+html.escape(r[0])+''.join(f'<td class="{col[x]}{" me" if i==4 else ""}">{sign[x]}' for i,x in enumerate(r[1:6]))+'<td>'+html.escape(r[6])); c[[Y,P,N].index(r[5])]+=1
o.append('</table>'); open('docs/FUNCTIONS.html','w',encoding='utf8').write('\n'.join(o)); print(c)
