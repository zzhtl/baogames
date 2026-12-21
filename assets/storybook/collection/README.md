# 街机和益智绘本素材

这些原画使用内置 ImageGen 生成，经过透明边缘裁切、等比缩放与图集打包。游戏把图片嵌进二进制，离线即可使用。所有图集按从左到右、从上到下的顺序读取。

| 文件 | 内容和排列 |
| --- | --- |
| `albums.png` | 6×4 格，每格 160 像素。依次为坦克、太空、横版冒险、丛林、泡泡、翻牌、舒尔特、色字、数独、华容道、连连看、记忆序列、找不同、规律、闪记、镜像、红绿灯、天平、汉诺塔、熄灯、编程、旋转、侦探。最后一格是编程棋盘上的机器人。 |
| `tokens.png` | 6×4 格，每格 120 像素。草莓、花、枫叶、蝴蝶、星、橡果、蘑菇、贝壳、龟、月、葡萄、鱼、太阳、云、雨、雪、风车、火、浪、山、船、伞、灯、书。翻牌按图配字，连连看使用同一组图案。 |
| `tools.png` | 3×2 格，每格 128 像素。熄灭的灯泡、亮灯泡、砝码、木环、观察和动手。数字和选中标记由游戏按状态叠加。 |
| `vehicles.png` | 4×3 格，每格 128 像素。两位玩家的坦克、四种敌方坦克、玩家飞船、侦察机、狙击机、轰炸机、补给机、首领。 |
| `platform.png` | 4 列，每格 128 像素。前两行各含站立、两帧跑步和跳跃，分别用于普通和火力造型。后面是蘑菇怪、绿龟、红龟、绿壳和红壳。 |
| `rangers.png` | 4×3 格，每格 128 像素。站立、跑动、卧倒、翻滚，五种机械对手，补给飞鸟、要塞和金色补给舱。 |
| `rush.png` | 1254×1254 像素，按 4×4 等分。第一行是小熊猫跑步、跳跃与滑行，第二行是四辆卡丁车，第三行是松树、枫树、路标与石头，第四行是木头、横杆、漂移赛车与小熊猫封面。 |
| `atelier.jpg`、`cosmos.jpg`、`lagoon.jpg`、`jungle.jpg` | 各 1280×720，分别为手工桌、太空、海湾和丛林远景。 |
| `horizons.jpg` | 2×2 格，每格 768×432。草原、地下、云端和城堡按关卡切换。 |
| `earth.jpg`、`cliff.jpg` | 640×160 的横版草土地块与 960×384 的丛林岩层，按地形宽度裁切。 |

<details><summary>生成和透明背景整理所用的原始提示词</summary>

**classic**

```text
Use case: illustration-story. One landscape 3-column 2-row sprite atlas of EXACTLY SIX separate large game-cover stickers on genuine transparent background. Perfect regular grid, each sticker centered within the middle 75% of its square cell, wide clean transparent gutters. Premium traditional gouache and layered cut-paper illustration, warm outlines, tactile paint and readable rounded silhouettes suitable for five-year-old children, upper-left light. Top row left to right: (1) olive and honey wooden toy tank, stubby cannon and tracks on a little brick platform; (2) stunning small blue-and-gold spacefighter with wide fins and a tiny bright exhaust and star; (3) a tiny grassy brick platform with a gold coin and an original orange-cap jumping explorer, no logo. Bottom row: (4) original bandana-wearing jungle adventurer with a colorful science-fiction blaster jumping among two leaves, no resemblance to an existing franchise; (5) friendly turquoise bubble-launching dinosaur with red, yellow, blue pearly bubbles overhead; (6) two chunky memory cards, sage leaf-pattern back and one card revealing a strawberry. No captions, letters, numerals or text, no backgrounds outside objects, no extra objects between cells. Six individually readable stickers only.
```

**puzzle**

```text
Use case: illustration-story. A landscape production SPRITE ATLAS, EXACTLY FOUR columns by TWO rows, eight isolated toy puzzle-game stickers on a truly transparent background. Eight equally sized square cells, ample transparent gutters, centered silhouettes filling only central 75%. Tactile children's gouache on cut paper, warm dark edges, bright but calm teal, amber, coral, cream. Top row left to right: (1) three cream number tiles clearly marked 1, 2, 3 in different positions; (2) a little wooden paint palette with distinct red yellow and blue dabs and a paintbrush; (3) a four-square sudoku notebook with a stubby teal pencil resting on it; (4) a little wood sliding puzzle with one empty slot and numbered tiles. Bottom row: (1) two identical red mushroom badges joined by a bent cord; (2) four red blue green and yellow sound pads in a simple diamond arrangement with a music note; (3) magnifying glass inspecting a ladybug on a little comparison card; (4) one standalone cute friendly turquoise wooden robot with cream face, two eyes, small red feet seen from the front. No words, no captions, no additional labels or guides. Eight clear objects, no surrounding scenes.
```

**training**

```text
Use case: illustration-story. One wide transparent sprite atlas, EXACTLY FIVE columns and TWO rows of ten individually centered, completely separate puzzle activity stickers. One item per square cell with safe transparent gutters. Premium picture-book gouache, layered paper texture and natural wood, bold rounded silhouettes suitable for five year olds, soft upper-left shadows. Top row in order: 1 a sequence of a red disc, blue square, yellow triangle on a little strip; 2 a three-by-three green memory board with three lit amber cells; 3 two mirrored butterfly wings with a clear vertical mirror between; 4 a little red-and-green stop/go traffic light; 5 a small level golden balance scale with two pans. Bottom row in order: 1 a tower of Hanoi with three graduated rings on a spindle; 2 a wooden plug tray with four small light bulbs; 3 cheerful mint robot stepping along arrow tiles; 4 a wooden asymmetric L-shaped tangram and one curved rotation arrow; 5 a magnifying glass hovering over colorful geometric counters. Distinct simple game objects, no text, no numerals, no boxes around cells, no background, no loose decorations in the gutters, no captions, no branding.
```

**treasures**

```text
Use case: illustration-story. A cheerful game-token atlas for children's memory and connect-pairs games. STRICTLY FOUR columns by THREE rows, EXACTLY TWELVE isolated objects on fully transparent background, one centered large object per equal square cell, generous transparent margins on all sides. Art direction: hand-painted cut-paper toy stickers, bold smooth cocoa outlines, upper-left light, few large readable shapes that survive at 22 pixels, no background islands. Top row left to right: ripe red strawberry with green cap; bright sunflower with big dark center; single emerald maple leaf; blue butterfly with open wings. Middle row: five-point golden star; warm brown acorn with cap; red-and-white spotted mushroom; turquoise scallop seashell. Bottom row: cheerful green turtle; a golden crescent moon; bunch of purple grapes; tangerine orange fish. No numerals, letters, labels, dividing lines, or extra objects. Make recognizability depend on silhouette as well as color.
```

**keepsakes**

```text
Use case: illustration-story. A professional memory-game sprite atlas on a truly transparent background. EXACT grid FOUR columns by THREE rows, twelve fully isolated, individually centered large stickers. Each object contained in its own equal square cell with broad entirely transparent gutters. Same warm hand-painted gouache and layered paper, simple toy silhouettes, strong cocoa outlines, soft light from upper left. Row 1 left to right: a golden sun with clear rays, a soft blue-edged white cloud, a single blue raindrop, a pale blue six-armed snowflake. Row 2 left to right: a tiny colorful windmill, a warm orange campfire, a curling turquoise water wave, a green mountain peak with a snowy summit. Row 3 left to right: a small red sailboat, a bright yellow umbrella, a little red paper lantern, an open blue storybook. No words, numerals, ground or colored background, no labels, no letters and no extra objects. Bold pictograms readable at 30 pixels.
```

**vehicles**

```text
Use case: illustration-story. Production videogame SPRITE ATLAS on true alpha, FOUR columns by THREE rows of twelve separate top-down TOY VEHICLES. Exact regular grid, each centered in its own square cell and not touching others. Orthographic TOP VIEW, all pointed straight toward TOP of cell, strong silhouette, painted wooden toy / children's gouache, serious readability at 30 px. Top row: (1) friendly golden amber toy tank with one short barrel pointing up and dark tracks; (2) friendly bright blue tank, one short barrel pointing up, white stripe; (3) brick-red small enemy tank with short barrel; (4) quick violet streamlined tank with two light stripes. Middle row: (1) orange power tank with gold star emblem; (2) chunky slate armored tank with two plates; (3) elegant blue-and-cream player spaceship with gold nose, teal swept wings and visible cockpit, nose facing TOP; (4) tiny red triangular scout spacecraft nose facing TOP. Bottom row: (1) slim violet twin-fin sniper spacecraft; (2) orange broad winged bomber spacecraft; (3) green cargo saucer with an amber cargo module; (4) a large indigo and coral mothership with faceted armored wings and golden reactor. Clear genuine transparent gutters around all 12, no land, floor, explosion, shadows extending beyond cell, captions or digits. No side perspective. Toy arcade art only.
```

**platform**

```text
Use case: illustration-story. Draw one real transparent orthographic SIDE-VIEW videogame sprite atlas. Strict FOUR columns by THREE rows, 12 independent equal square cells with transparent gutters. All characters fully in frame and facing RIGHT, feet aligned at bottom of each cell with margin. Warm gouache and cut-paper wood-toy shapes, strong silhouettes readable at 28 px. Original little trail explorer with an ORANGE brimmed cap, blue-teal overalls, small brown backpack and brown boots, no logo, no moustache. Row 1: the SAME explorer (1) upright standing, (2) running right left boot forward, (3) running right right boot forward, (4) jumping with knees up. Row 2: the SAME explorer in cream cap and coral fire-suit (1) standing, (2) running left boot forward, (3) running right boot forward, (4) jumping with knees up. Row 3 four DIFFERENT small arcade creatures: brown chestnut mushroom critter with two feet and bold brows; green-shelled standing turtle, red-shelled standing turtle, a low empty green turtle shell with cream rim. No background, no scenery, no text, no extra objects. Exactly twelve isolated sprites.
```

**rangers**

```text
Use case: illustration-story. One children's jungle arcade sprite sheet, FOUR columns by THREE rows, exactly twelve isolated sprites on genuine transparent background in a precise regular grid. Side-view figures facing RIGHT, whole silhouette and equipment inside own cell with transparent margin. Original hand-painted picture-book gouache, strong warm outlines, adventurous toy-like designs, crisp at small size, no real-world insignia, no realism. Row 1 same smiling bandana explorer with dark hair, red headband, teal vest, tan boots and a blue-and-amber toy ray blaster: standing aiming horizontally right; running to the right; lying prone aiming right (strong horizontal silhouette); tucked in a midair somersault. Row 2, four distinct playful mechanical patrol opponents: green walking scout robot; blue long-lens lookout robot; orange jumping spring-leg robot; big maroon armored robot. Row 3: violet rapid-fire toy sentry robot; golden falcon with open wings carrying a small supply pod; rounded indigo fortress robot face with a clearly visible coral core; a small golden supply capsule with teal trim. No text, captions, labels, ground or scenery. Restrict every item to the interior of its grid cell and separate with transparent gutters.
```

**red-shell**

```text
Use the bottom-right illustration in this reference sheet as the model: a short, empty tortoise shell seen from the side, facing to the right. Produce only one centered empty shell, same soft watercolor/on-paper toy aesthetic and bold warm ink contours. Change its green domed plates to the brick-red and coral color in the red turtle beside it. Keep the warm cream rim and dark empty entrance at the right. No head, no feet, no turtle character, no letters. Preserve that shell's proportions and orientation. Completely transparent background, no floor, cast shadow or surrounding glow, crisp readable silhouette at 32 px.
```

**atelier**

```text
Use case: illustration-story. A beautiful full-bleed 16:9 overhead children's craft-desk background plate for a puzzle videogame. Bright but restrained gouache and cut-paper picture book art in cream, amber maple, celadon and turquoise. Quiet warm pale mint tabletop or work mat in the central 78 percent of the picture, with a delicate paper grain, no markings. Only the far outer margins show small clusters of physical art supplies: a couple of sharpened natural colored pencils and a curled paper ribbon in one corner, wooden shape cutouts in another, a sprig and small stack of colorful paper at the bottom edges. Charming sunlight and soft paper shadows. The center will hold actual interactive game boards, so it must remain very empty and low contrast and absolutely no letters, numbers, instructions, grid, game board, hands or characters anywhere. Edges detailed enough to frame both 4:3 and widescreen crops.
```

**cosmos**

```text
Use case: illustration-story. Wide 16:9 premium gouache-and-cut-paper background plate for a child's space arcade game. Rich indigo outer space in the central 75%, quiet sparsely dotted distant tiny subdued stars, layered blue nebula paper washes. A large teal ringed planet cut off by the upper-left frame, a small amber moon near the far right margin and a distant violet planetary horizon barely grazing the bottom corners. Clear matte shapes, luminous rims, tactile painted paper, deep value separation for bright foreground gameplay sprites. No craft, projectiles, UI, lettering, bright points that could be confused with targets, or objects at the center.
```

**lagoon**

```text
Use case: illustration-story. Full bleed 16:9 underwater lagoon illustration to sit behind a children's bubble-matching arcade game. Cobalt-teal to turquoise clear water, gentle shafts of sunlight from above and subtle gouache paper grain. A quiet low-contrast blue-green open-water center for game pieces. Silhouetted rounded kelp and warm coral fans along the far sides, sandy shallow seabed with tiny shells only at bottom edges. Layered cut-paper depth and cozy picture-book brushwork, playful but uncluttered. No bubbles or floating circles that could be mistaken for interactive pieces, no creatures, no platforms or obstacles, no text or UI.
```

**horizons**

```text
Use case: illustration-story. One landscape illustration atlas, a strict 2 by 2 grid of FOUR borderless different 16:9 SCENIC BACKGROUND PLATES. Each of the four equal rectangles is a full distinct wide videogame panorama. No objects cross between quadrants, no gutters, no dividing strokes, no text. Same premium gouache and layered cut-paper style, softly lit and evocative. TOP LEFT: turquoise day sky, round sunlit cloud clusters and rolling sage-green distant hills. TOP RIGHT: mysterious deep blue underground limestone cavern with hanging stalactites and isolated dim turquoise crystals on side walls. BOTTOM LEFT: high-altitude apricot and lavender sunset above a sea of clouds with far indigo hill silhouettes. BOTTOM RIGHT: warm dark plum fortress interior with rhythm of distant rounded stone arches and a faint amber glow at their bases. In every scene reserve central horizontal zone for moving foreground characters. No foreground platforms, characters, collectible coins or objects, no UI, no labels; pure distant scenery only.
```

**jungle**

```text
Use case: illustration-story. Wide seamless-feeling horizontal 16:9 background panorama for an original jungle side-scrolling arcade adventure. Layered tropical trees and huge soft mountain silhouettes with a winding distant river, sky sage-blue and peach morning light, broad muted turquoise midground foliage; a few distinctive leaves at far left and right. Warmly painted picture-book gouache on cut paper, adventurous and inviting, enough depth for parallax. Keep horizon low and middle light blue-green so small saturated foreground characters remain immediately legible. No characters, structures in the foreground, platforms, ground level to stand on, letters, logos, or interface; all scenery must read as distant and noninteractive.
```

**earth**

```text
Use case: illustration-story. A flat seamless horizontal videogame terrain TEXTURE ATLAS for a premium cut-paper and gouache children's side-scrolling game. Landscape image with TWO equally tall horizontal strips, no gap or surrounding margins. TOP HALF is a side-on cross section of a sunny grassy platform: thin lush scalloped spring-green turf along the exact upper edge, then continuous warm ochre and caramel earth filling the rest with a few pebbles, rounded paper strata and roots. BOTTOM HALF is a contrasting tropical rocky riverbank: narrow dark jade moss rim exactly at the top of THIS lower strip, then layers of slate turquoise and muted terracotta bedrock with stone veins. Both strips run FULL BLEED from left to right and their left and right ends tile seamlessly. Each strip is solid from its very top edge all the way to its bottom, no sky, no grass blades protruding, no characters, plants, items, square bricks, outlines around the panels, text, labels or UI. Child-friendly crafted material with visible texture and a clear platform top.
```

**cliff**

```text
A single seamless side-scrolling platform game's jungle cliff cross-section material, landscape panoramic 16:9. Full bleed orthographic SIDE cutaway, not isometric and not a landscape painting. Fill the entire rectangle with ground, with a thin straight lush green grass and tiny moss lip flush along the full upper edge, grass occupies only top 4 percent, absolutely no sky anywhere. Immediately below are layered olive umber soil and warm grey sedimentary stone ledges. Design the rock layers as long, calm, subtly undulating horizontal veins that span the image; a few slim roots and occasional little smooth pebbles at the top quarter, the lower half quietly shades into a deeper bluish forest earth. No large individual cobblestones and no diagonal high-contrast zigzags. Left and right edges match at the same heights for easy horizontal scrolling. Sophisticated softly textured gouache and cut-paper children's book art, muted and restrained tonal variation, the playable characters on top will be visually more important. No text, border, sky, side margins, isolated platforms or foreground actors.
```

**tools**

```text
Use case: illustration-story. One small educational game asset atlas, THREE columns by TWO rows, exactly SIX isolated flat-front toy objects on true transparent alpha. Tone: polished hand-painted gouache, warm cocoa outlines, rounded natural wood and rich teal accents, readable at 35 pixels. Single object centered in each equal square cell with transparent margin. TOP ROW: (1) one switched-OFF dusty blue frosted round lightbulb with visible unlit filament and brass socket, (2) same exact bulb size and silhouette warmly illuminated in gold with bright cream filament, (3) a classic honey brass balance weight with a loop handle and a LARGE EMPTY smooth flat face to overlay a number. BOTTOM ROW: (1) single creamy natural wood tower-of-Hanoi stacking ring, wide shallow elliptical doughnut seen slightly from above and front, central shaft hole visible and a thick beveled front lip; (2) one simple friendly open eye symbol on an oval teal timber badge, representing watching; (3) one simple pointing index finger pressing a small button on a matching turquoise badge, representing your turn. No numbers, no text, no caption, no ground, no rendered white paper backdrop, all gutters fully transparent.
```

**training-cut**

```text
Background extraction only. This is my existing 5-column, 2-row game icon atlas. Keep each of the TEN toys exactly in the same grid position and preserve every colored part, silhouette and true white details of the toys. Remove the white paper background and the grey cast shadows BETWEEN the toys. Every gutter and all four outer corners must have alpha=0, not translucent white. No compositing onto white or checkerboard. Return isolated matte wooden toy stickers on a completely transparent canvas with the original aspect ratio. Do not redraw captions or add anything.
```

**classic-cut**

```text
Background extraction only. Preserve all six illustrated objects and their ivory sticker outlines in this 3-column, 2-row atlas, in the exact same positions and with the same silhouettes. Remove the cloudy colorful glow and paper background from the gaps between every object. All pixels outside the die-cut sticker outlines must be truly transparent with alpha=0, including the spaces between stickers. Return a correctly isolated transparent sprite sheet with the original composition and aspect ratio. No new art or lettering.
```

**keepsakes、vehicles、platform、rangers 的透明背景整理**

```text
Background extraction edit only. This is my 4-column by 3-row sprite atlas. Preserve every one of its twelve colorful objects, original exact position, edges, aspect and internal white details. Remove the pale backdrop, glows and ALL shadows outside the silhouettes between the items. All four corners and every clear gutter must have alpha=0, truly fully transparent, not translucent white, not a tinted sheet. Keep clean antialiased edges. No new design or writing. The resulting atlas must work directly on top of a dark game scene.
```

</details>
