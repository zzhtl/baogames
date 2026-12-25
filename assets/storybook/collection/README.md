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
| `fleet.png`、`mine.png` | 3×3 飞翼赛车图集和 3×2 矿车图集，含车辆姿态、金环、矿石、路障、路牌与终点旗。 |
| `explorers.png`、`roles.png`、`heroes.png` | 三张 4×4 透明角色图集，分别用于格斗、深海和滑翔，空中护航和忍者潜行，以及骑士、法师和驯龙。各行按原图的留白边界裁取。 |
| `coasts.png`、`voyages.png`、`workshops.png`、`realms.png` | 2×2 背景图集。依次用于赛道和浮岛、深海和空中航线、月夜庭院、城堡和山谷。 |
| `islanders.png` | 1254×1254 像素，4×4 格。前两行是八只星灵，第三行是小铃鼠、雾灵、风铃和石柱，第四行是两队机器人、木箱和颜料桶。边界按原画留白取值。 |
| `islands.png` | 1672×941 像素，2×2 格。从左上开始依次为森林遗迹、彩旗码头、白昼山谷和月湖夜景。 |
| `atelier.jpg`、`lagoon.jpg`、`jungle.jpg` | 各 1280×720，分别为手工桌、海湾和丛林远景。 |
| `horizons.jpg` | 2×2 格，每格 768×432。草原、地下、云端和城堡按关卡切换。 |
| `earth.jpg`、`cliff.jpg` | 640×160 的横版草土地块与 960×384 的丛林岩层，按地形宽度裁切。 |

<details><summary>生成和透明背景整理所用的原始提示词</summary>

**islanders**

```text
Use case: illustration-story. A square game-ready sprite atlas, strict 4 columns by 4 rows with SIXTEEN separate illustrations on genuinely transparent background. All 16 cells equal square size. Each subject centered precisely in its cell, completely inside the central 82%, with generous blank, transparent padding on every side. Premium original all-ages adventure game. Charming hand-painted gouache, saturated jewel colors, confident dark ink contours, tactile layered paper, soft light from upper left, bright highlights, strong chunky silhouettes and expressive eyes, distinct designs readable when tiny. Absolutely no grid marks, scenery, floor, cast shadows, glow, letters, text, captions or numbers. No borrowed characters. Full body. Rows 1 and 2 are 8 different adorable but fierce fantasy spirit animals in dynamic battle stance, three-quarter side view looking RIGHT:
Row 1 left to right: (1) a bright emerald fawn spirit with a big golden flower and leafy antlers, (2) a plump coral-orange red panda spirit with a fiery mane and flame tail, (3) round turquoise axolotl spirit with a navy tail and sky-blue frills, (4) bulky green mossy boulder bear with tiny branches on back.
Row 2 left to right: (5) red and orange volcanic ram with curved golden horns, (6) sleek deep blue orca spirit with white wave-pattern fins floating in air, (7) jade owl forest spirit with wide leafy wings and a cream face, (8) royal violet storm dragon with golden horns, magnificent but friendly.
Row 3 left to right: (9) a small adventurous tan mouse knight with oversized round ears, scarlet scarf, short brass sword, teal hooded cape, facing right ready to run, (10) a mischievous purple smoky floating ghost with bright amber eyes, (11) an ornate hanging bronze wind bell with gold highlights and a long red tassel, (12) a weathered carved square stone pillar capped with emerald moss in three-quarter overhead view.
Row 4 left to right: (13) small round friendly toy robot in bright turquoise armor holding an oversized turquoise paintbrush, (14) rival round robot in hot pink armor with a big pink paintbrush, (15) single wooden shipping crate with diagonal slats viewed from above and slightly in front, (16) a large artist's tilted paint bucket spilling turquoise and pink paint. Everything separate and isolated, no overlaps.
```

**islands**

```text
Use case: illustration-story. A landscape game background atlas EXACTLY TWO by TWO even grid of four DIFFERENT borderless RECTANGULAR full bleed 16:9 background paintings for a beautiful children's console adventure. Each scene fills its quadrant edge to edge. No gaps, no gutters, no frames. Delightfully rich hand-painted gouache with visible paper grain and layered paper-cut shapes and dynamic color. Bright but sophisticated colors with light shafts, atmospheric depth, lively details near outer edges. No living characters or animals, no items, no UI, letters, numbers, grid lines, logos, text, or game objects anywhere.
TOP LEFT quadrant: Looking vertically down, orthographic top-down adventure map background. Enchanted woodland shrine clearing in dappled morning light. Delicate cracked sage, soft green and light jade flagstone floor covers the entire middle 80% of the width and height, with faint subtle circular engraving at center. Ferns and broken stone blocks, tiny flowers, dense leafy canopy and vines ONLY at outer edges. The playable floor must be flat and unobstructed.
TOP RIGHT: Another strictly orthographic top-down overhead background, a playful sunny tropical floating festival raft. Wide empty playing surface of light cream blond wood planks with tiny bolts, worn traces of white sports boundary markings. Big open empty uniform floor across central 80%. Surrounding outermost 8% of edges show turquoise water, knotted ropes and festive triangular pennants, picturesque dock details. No paint splashes or obstacles yet.
BOTTOM LEFT: Cinematic wide fantasy valley, side view with layers of mountains and high waterfalls, luminous mint grasses in foreground around edges, lush jade hills, warm sunshine with white puffy clouds and distant dreamy sky islands, broad sunny unobstructed meadow in the lower third to place two characters upon later.
BOTTOM RIGHT: Cinematic wide late dusk sky above a magical indigo mountain lake with a full glowing peach moon, coral and lavender clouds, ancient pagoda on far shore, golden floating lanterns, quiet open blue-violet clearing and wild flowers in lower third for two characters.
Four striking polished background landscapes, differentiated and perfectly separated at exact middle of image in both dimensions.
```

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

<details><summary>内置 ImageGen 原画提示词（云港护航、矿车、赛车与第 44～50 号游戏）</summary>

**fleet**

```text
Use case: illustration-story. Square professional cutout game sprite atlas. EXACT 3 by 3 grid, nine isolated illustrations, centered each inside its own equal square cell with completely transparent background and generous safe transparent gutters. Very polished children's game art, richly handpainted gouache with warm ink outlines and glossy highlights, bright clean colors, chunky clear silhouettes. This is an original high-speed hover-rally of futuristic chunky enclosed offroad racing sports cars with big wheels and winglets. Absolute straight REAR VIEW looking ahead into the scene, slight view of the roof, NO side view unless specified. No visible drivers. No text or numerals, no markings on gutters, no background, no ground shadows. Every cell stands alone.
Top row left to right: (1) the HERO, straight rear view of a chunky sleek sunset-orange and pearl-white wide rally sportscar with vivid cyan strip lights, angular rear wing, four thick black all-terrain tires, two big turbine exhausts, (2) the EXACT SAME orange rally sportscar seen from behind but sliding sideways in a sharp drift to the LEFT turned 30 degrees, (3) the EXACT SAME orange car rear view with two wide outstretched aqua-blue delta wings deployed sideways like a hang glider, in flight, fit both wings fully within the cell.
Middle row: (4) rear view of a violet futuristic buggy with neon hot pink tail lights, (5) rear view of acid lime and navy rally car with big rear spoiler, (6) rear view of a cobalt blue racing pickup.
Bottom row: (7) same hero orange car in an exciting dynamic FRONT three quarter view to use as a collectible icon, (8) freestanding big glowing golden speed hoop straight-on front view, transparent empty center surrounded by beautiful metallic gold trim with little teal lights, (9) a single checkered black and white race flag on a short pole with red trim. Nine totally separate high-contrast sprites on true alpha.
```

**coasts**

```text
Landscape videogame atlas, EXACTLY 2 COLUMNS x 2 ROWS of four even DIFFERENT borderless 16:9 panoramas filling every quadrant. Premium gouache and layered paper-cut children's console game backgrounds. Clear light, hand painted with painterly detail, rich bold colors, atmospheric depth and beautiful dynamic composition. No characters, text, UI, vehicles, road or any letters. No gutters or frames. Empty play space toward the center.
TOP LEFT: Carefree sunny summer high speed coastal racing vista. Scene framed by cliffs and a few palm leaves at the outer edges, broad turquoise ocean, misty island mountains with white wind turbines, huge white clouds, several bright hot air balloons high in sky, an art deco harbor town in the center distance. Main horizon halfway up the picture, water below. No track or road.
TOP RIGHT: View from a racetrack at dusk over a deep canyon of rocky mesas. Dazzling coral and purple sunset, brilliant golden sun with striped cirrus clouds, futuristic glass towers with tiny electric lights, waterfalls and great elegant suspension bridges against a deep violet mountain range. No foreground objects. Main horizon halfway up image.
BOTTOM LEFT: Distant backdrop for a side-view platform fighting stage above a sea of clouds. Captivating sky-blue daytime panorama of ancient Japanese inspired cliffside shrines and waterfalls on distant islands suspended in the sky, red autumn maples framing outer edges only. Large central empty space, just air, mountains and cumulus clouds; no foreground ground or platforms. Do not put any characters in it.
BOTTOM RIGHT: Strict vertical overhead map of ONE round tropical island, sandy beach surrounded by a thin frame of turquoise sea with ripples on all sides. Top-down orthographic. Island fills the whole quadrant except for outer 8 percent margins of water. Soft grassy open meadow in center 75%, a faint cream path, scattered tiny patches of flowers. One wooden jetty sticks into ocean at right; little rocky shoals, palm clusters only on far edges. Flat lawn perfectly clear to place game buildings later. No buildings, characters, furniture, harvestables, grid lines or text. Keep quadrants precisely aligned with central split along both axes.
```

**mine**

```text
Use case: illustration-story. A polished videgame SPRITE ATLAS, landscape 3:2 ratio. Exactly THREE columns by TWO rows, six isolated illustrations, equally sized square cells on completely transparent background. Generous empty gutters. Strong friendly adventure game art in richly hand-painted gouache and layered paper, glossy gemstone highlights, warm dark ink contours, high readability even when tiny. Each subject fully inside 85% of its cell. Side view orthographic original game sprites. NO scenery, no background, no tracks on the ground, no letters, words, captions, grid, shadows or borders.
Row 1, from left to right: 1) adorable chestnut brown mole miner with orange brass hard hat and lit headlamp grinning excitedly, riding in a sturdy little TURQUOISE MINE CART with brass trim, two dark metal wheels, cart is facing RIGHT in direct side view; 2) EXACTLY SAME mole miner and turquoise mine cart facing right, this time a huge golden metal DRILL cone extends from the FRONT of the cart to the right; 3) single faceted glowing aqua-blue large emerald-cut gem with bright white facets, a collectible.
Bottom row left to right: 4) a square obstacle block of jagged charcoal coal and brown rocks with a prominent crack and bright amber glowing veins; 5) a single chest-high portable horizontal industrial race barricade with diagonal orange and white stripes, two short metal legs; 6) upright racetrack roadside arrow sign pointing RIGHT with a bright golden right chevron on a navy square, cyan rim and a thin steel mounting post below with base. Clean silhouettes, no checkerboard, true transparent alpha everywhere outside subjects.
```

**voyages**

```text
Production game BACKGROUND ATLAS — a wide 16:9 picture containing four completely separate 16:9 paintings arranged on EXACTLY a 2x2 grid, aligned at the center both horizontally and vertically. Absolutely no frames, no padding, no gutters, no lettering, animals, people, treasure, UI, game objects, vehicles, balloons or bubbles. All four pictures are premium lush gouache and carefully layered paper-cut landscape game backgrounds. Children's storybook luminosity and strong atmosphere, tactile brushwork. Keep the empty playing areas generous with low contrast and soft detail to layer bright game elements over later.
TOP LEFT quadrant: stunning side view in the deep ocean. Bright water surface runs across the upper edge with shimmering golden sunbeams filtering down. Turquoise upper water fading down through quiet cobalt blue. Coral reef in salmon and red kelp only at bottom 10% and the far sides. Central 85% is open water.
TOP RIGHT quadrant: side view underwater at night, deep indigo luminous ocean, distinct bright rippling surface at the very top, sunken stone ruins, sea grasses and luminous purple and pale aqua corals on the bottom edge and outer edges, central 85% is empty dark blue open water.
BOTTOM LEFT quadrant: high-altitude side-scrolling scenic panorama of an astonishingly beautiful sunny bright azure sky, tiny soft white clouds at top and rolling cloudscape at bottom rim. Far below lie layered verdant mountains and a river winding out to sea near the bottom edge. Calm and inviting wide open air, vast center clear and blue, no obstacles, no aircraft, no birds.
BOTTOM RIGHT quadrant: high-altitude side-scrolling panorama of apricot and soft rose gold twilight sky, coral clouds along upper edge, a warm small glowing sun, a misty ocean of lavender clouds low in the frame, purple and indigo mountaintops breaking through far below along the bottom edge. Huge unobstructed empty gradient sky in the middle. Perfect four panel separation.
```

**explorers**

```text
Use case: illustration-story. A professional 4 by 4 (16 cells) square GAME SPRITE ATLAS on transparent background. Exactly FOUR columns and FOUR rows. Each cell equal square with a generous completely transparent gutter, every subject fully inside the central 85% of its own cell. Centered character silhouettes, beautifully polished gouache layered paper videogame look. Vibrant clean colors, sketched dark ink outlines, bright upper left light, readable at small size, no cast shadows. No text, letters, badges, captions, grid lines, background scenery or filler objects. Original designs.
Row 1: 4 profile sprites looking to the RIGHT for a friendly platform boxing game: (1) athletic rust-red squirrel with huge bushy tail wearing teal uniform and golden boxing gloves raised in front of him (2) the SAME red squirrel in teal uniform punching to right with extended golden glove (3) athletic white arctic wolf in purple uniform and purple boxing gloves ready to fight (4) SAME white wolf punching right with extended purple glove.
Row 2: underwater adventure (5) adorable yellow tiny one-person explorer SUBMARINE facing RIGHT, big circular glass porthole with little otter pilot, brass propeller and bright headlight, no bubbles; (6) one elaborate wooden treasure chest with gold bands and glowing aqua jewels, slightly open; (7) a mysterious violet bioluminescent jellyfish with chunky pink tentacles; (8) big clear round turquoise air bubble containing two smaller air bubbles with white highlights.
Row 3: side scrolling hang-gliding game, strictly SIDE VIEW pilot facing RIGHT in flight: (9) little red panda adventurer hanging UNDER a bright orange and cream triangular delta glider with turquoise accents, gripping the control bar, soaring right, (10) same red panda with same glider angled up a little, (11) friendly white seagull with wings fully spread, (12) a puffy white cumulus cloud puff with three blue curly lines of wind swirling upwards.
Row 4: (13) lush palm tree on a tiny circular sandy islet, (14) a single dark storm cloud with a sharply defined yellow lightning bolt coming down from it, (15) a bright orange and cream hot air balloon with a small wicker gondola below, (16) one sizable pink conch shell with an oversized glossy white pearl in it. Each item isolated, NO frames, completely transparent everywhere except the subjects.
```

**roles**

```text
Use case: illustration-story. Production sprite atlas. Square 4 by 4 grid of 16 separate high quality game illustrations, on true transparent background, precisely 4 columns 4 rows, centered fully inside each cell with generous clear transparent gutters, no shadows outside. Cozy saturated gouache action RPG children's game, jewel colors, layered paper, expressive characters, highlights and bold dark contours. Original designs. No text, letters, numbers, rectangles, grid lines or visible scenery between sprites. Large shapes with tactile texture readable at thumbnail size.
Top row, four aircraft exactly in side view. (1) heroic cute golden and sky blue vintage propeller aeroplane flying RIGHT with rabbit aviator in goggles and red scarf, friendly; (2) a large orange and cream civilian airship air-mail dirigible with brass gondola also flying right; (3) mechanical flying purple steel hornet DRONE facing LEFT with glowing visor and metal wings, (4) imposing oversized red armored mechanical wasp mothership airship boss facing LEFT with brass nose and violet glowing reactor.
Second row: (5) adorable quick black cat ninja in dark blue shinobi hood and red scarf running RIGHT, (6) a small toy wooden sentry robot in red lacquer armor looking right holding a lantern, (7) an ancient rolled parchment scroll tied in scarlet ribbon, (8) a compact round dense green bush, overhead view.
Third row: (9) cute alert black and white sheepdog with yellow bandana standing facing right, (10) cute single round fluffy woolly white sheep with charcoal face and hooves facing right, (11) young adult female alchemist in green dress with tall purple wizard hat holding a glowing potion in her hands, (12) an iron cauldron filled with bubbly iridescent teal liquid on little feet.
Bottom row: (13) a merry friendly bearded dwarf blacksmith wearing a brown apron with big brass hammer, (14) a heavy smith hammer with long wood handle tilted diagonally, (15) steel anvil with a small orange glowing metal ingot on top, (16) a beautiful completed silver sword with golden and teal crossguard, angled up to the right with sparkling blade. No shared shadows. Exactly sixteen matte, totally separate illustrations on actual transparent background.
```

**workshops**

```text
Use case: illustration-story. Landscape videogame background atlas with EXACTLY two columns, two rows, FOUR full bleed 16:9 aspect panoramas of equal size. No gutters, no borders, no transitions between panels, split precisely along center of both axes. Luminous gouache handpainted adventure game, intricate layered paper crafts, saturated interesting jewel colors, inviting luxurious storybook style. No text, no lettering, no people, animals or game objects.
TOP LEFT: orthographic top-down overhead view of an empty moonlit courtyard with blue slate floor in a secret night garden. All center 85 percent of the image is uninterrupted flat and quiet, perfect for a gameplay grid. Dark hedge, overgrown Japanese stone walls, ornamental rooftops and glowing tiny red lanterns ONLY along the very outer edges. Deep indigos and vibrant jade. No visible grid, no shadows or obstacles in center.
TOP RIGHT: orthographic top-down overhead view of an idyllic lush grassy field in a valley in spring. Wide open uninterrupted sunlight green meadow with soft grass texture filling most of image. A few daisies, tiny flowers, trees, white fences only at outermost sides framing the empty green field. No obstacles, buildings or animals; even quiet low-contrast center.
BOTTOM LEFT: Straight-on view of a gorgeous sunlit apothecary workshop interior in a fantasy village with cozy warm rustic wood, stained glass window glowing in the middle back, rich teal shadows, shelves of glowing elixirs, brass pots and little hanging plants at the sides. Visible broad empty wooden counter surface runs from 52% of this quadrant down to its lower edge. Center clear and quiet. No signboards or cauldrons on counter.
BOTTOM RIGHT: side view of a dramatic warm blacksmith fantasy forge interior, handsome stone arches, blue slate walls, deep ember red and gold inner glow to the left, dark oak and leather. Ornate tools hanging on the far walls and flickering embers, wide clear unoccupied low contrast center stage. Big empty workshop bench in lower 30%. No tools or anvil in center foreground.
Precisely four separate compositions.
```

**heroes**

```text
Square 4x4 transparent production SPRITE ATLAS of 16 separate beautiful painted characters and objects from an original family friendly fantasy action RPG. Exactly 4 columns by 4 rows in a precise regular square grid, one centered full-body character inside each equal square with 12% transparent safe area on EVERY edge. Tactile hand-painted gouache, layered paper animation look, deep warm outlines, jewel colors and luminous rim light, strong clean silhouettes and expressive faces readable at 40 pixels. No backgrounds, squares, rects, dividers, glow outside objects, scenery, captions, numbers, letters or shared shadow. All isolated on true transparent alpha.
First row side view looking RIGHT: 1) a stout noble young badger knight in shiny silver knight armor, blue cape, gold trim, sword in hand, round blue shield, 2) same badger knight swinging sword forward and extended right, 3) same badger knight crouching with shield raised at his right side, 4) defiant red wooden goblin knight with horned helmet, wooden club.
Second row, detail limited to large shapes: 5) friendly heroic young woman sorcerer in magnificent violet wizard hat and teal robe brandishing a long golden staff with a blue crystal looking right, 6) charming stone guard tower with blue peaked roof and small blue flag flying on top, 7) fierce horned purple eye flying bat monster looking left, 8) hulking reddish brown stone giant with glowing lava cracks stomping towards left.
Third row, dragon rescue: 9) young adult tan skinned dragon trainer with curly brown hair, boots, golden scarf and turquoise traveling clothes, three-quarter front facing right, no weapons, 10) adorable little emerald green hatchling with golden horns and orange wing membranes sitting facing right, 11) same happy green baby dragon flying facing RIGHT with wings spread, 12) handsome dark indigo dragon with icy blue mane and large white wings looking RIGHT.
Fourth row individual icons: 13) round orange fireball, flaming tail towards LEFT; 14) brilliant faceted blue ice shard with trail of snow sparkles towards LEFT, 15) single strong square wooden cage with iron bars and padlock, 16) a round white egg with teal spots about to hatch. Exactly sixteen completely separate transparent sprites.
```

**heroes 的透明背景整理**

```text
Background extraction only for this 4 by 4 game sprite sheet. Keep all SIXTEEN painted colored sprites EXACTLY as in the input image, in identical order, same positions, material texture, internal whites, details, proportions, pose and shape, all separated by transparent gutters. Remove every pixel of the white paper background, floor shadows, and outer glow BETWEEN and behind all subjects. Every gutter and corner must be fully transparent with alpha=0 so the characters look correct on a black screen. True transparent PNG cutouts. No diffuse translucent paper, no colored shapes or boxes behind the characters. Keep dark crisp clean edges. Do not merge items or add any objects.
```

**realms**

```text
Original family-friendly action adventure videogame artwork. One landscape 16:9 atlas with EXACT GRID of TWO columns by TWO rows, four evenly sized borderless 16:9 backgrounds perfectly separated at exact center horizontally and vertically. Full-bleed edges with no seams or gutters. Premium immersive handpainted gouache game art with luminous skies, warm and cool color contrast, atmospheric perspective and layered detailed paper cutouts. No people, letters, writing, numbers, interface, creatures or items in any panel.
TOP LEFT quadrant: A dramatic SIDE-VIEW knight fighting arena. Gothic castle inner hall, massive stone arches and high round stained glass windows lit by sunset, hanging blue and gold banners without symbols. The bottom quarter of scene consists of a completely level horizontal stone balcony, empty, unobstructed, front edge near the bottom, that characters can stand on.
TOP RIGHT quadrant: Elevated near overhead view of a walled green castle meadow at dawn. A long stone castle wall with blue roofs and flags on the very LEFT edge of the frame only. Calm open fresh green grass fills 80 percent of the view (game lanes go from left to right); stones, oak trees and mountains on the very outer edges. No objects in the playfield.
BOTTOM LEFT quadrant: Lush dragon sanctuary, directly overhead in a magical valley. A large lawn of softly textured grass at center, rim of flowering bushes, small crystals, rocks, and an aqua stream running around the outer edges. Soft sunlight filtering through leaves. NO obstacles in the middle 80 percent. Ready to place gameplay actors on it.
BOTTOM RIGHT quadrant: An extra SIDE-VIEW battle arena in a volcanic cave, soft reds and ambers lighting tall dark basalt columns framing an open view of a distant glowing volcano in the middle under plum sunset clouds and floating embers. Empty level dark ledge forming the bottom quarter, straight and flat, no foreground props. Exactly 4 complete scenes.
```

</details>
