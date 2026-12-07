# 绘本游戏美术

迷宫探险、炸弹迷宫、推箱子和六款棋类使用同一组森林绘本插画。原画通过内置 ImageGen 生成，游戏内嵌缩放后的素材。透明图集按行从左到右排列。

| 文件 | 用途 |
| --- | --- |
| `meadow.jpg` | 1440×810 的场景背景，按显示比例取景 |
| `panda.png` | 小熊猫探险角色和棋类教学向导 |
| `covers.png` | 3×3 封面，每格 192 像素，依次为象棋、围棋、军棋、国际象棋、跳棋、黑白棋、迷宫探险、炸弹迷宫、推箱子 |
| `tiles.png` | 3×3 地图图集，每格 160 像素，含树篱、石墙、裂砖、木箱、目标垫、归位箱、开门、关门、钥匙 |
| `chess.png` | 6×2 木雕棋子，每格 128 像素，上排白方、下排黑方，均为兵、马、象、车、后、王 |
| `arcade.png` | 4×2 炸弹迷宫角色与特效，每格 128 像素 |
| `hedge.jpg` | 288×288 的连续树冠纹理，覆盖相邻的 3×3 格 |

<details><summary>原画生成提示词</summary>

**meadow.jpg**

```text
Use case: illustration-story. Create one landscape 16:9 background painting for a premium preschool woodland board-game collection. A sunny quiet clearing made from layered hand-cut paper and soft gouache, a soft duck-egg sky, distant celadon hills, deep pine and turquoise leafy branches framing the top corners and low meadow borders, tiny buttercup and coral wildflowers nestled at the bottom edges. Rounded tree silhouettes with light coming from the upper left, subtle tactile paper fibers and restrained soft shadows, polished contemporary children's picture book art. Concentrate distinctive landscape detail at the edges and across the top and bottom strips; keep the central 70 percent spacious and low contrast so real interactive boards will be laid over it. Full bleed illustration, no text, lettering, typography, characters, signage, logos, board, cards, UI, paths, or gameplay objects.
```

**panda.png**

```text
Use case: illustration-story. A single original red-panda explorer mascot sticker for a premium children's woodland puzzle game, isolated on a genuinely transparent background. Large expressive russet red-panda head facing the viewer, small rounded ears, creamy white eyebrows and face patches, dark cocoa triangular nose, two large friendly dark eyes with tiny highlights and warm cheeks, smiling softly with one small paw raised. A tiny turquoise neck scarf tucked below the chin and a single honey-yellow leaf on it. Compact head-and-paws bust with a nearly circular silhouette, designed to read when just 30 pixels high. Hand-cut paper shapes with subtle gouache grain and a confident deep-umber silhouette edge, modern children's picture-book art, lit from upper left. Centered square composition with the whole silhouette in frame and minimal clear padding. No opaque background, scenery, extra objects, lettering, or watermark.
```

**covers.png**

```text
Use case: illustration-story. One production-ready square sprite atlas for a woodland children's board-game menu. EXACTLY THREE equal columns and THREE equal rows of isolated, individually centered toy diorama stickers on a transparent canvas. Each occupies only the central 76% of its cell, with generous transparent gutters, no touching, and no dividers. All nine have the same large friendly forms, premium cut-paper storybook style, lightly textured matte paint, dark umber edges, soft upper-left illumination and a slight three-quarter top view. Read clearly at 60 pixels. Top row left to right: (1) two stacked circular ivory Chinese xiangqi discs with concentric red lacquer rims and a red engraved traditional chess mark, (2) several polished black and ivory Go stones on a small honey grid with intersecting lines, (3) upright blue and coral rectangular army board-game tiles with a tiny pennant. Middle row: (4) dignified cream chess knight beside a small dark pawn, (5) a six-pointed teal Chinese-checkers star board with coral and blue marbles, (6) a green Reversi board with black and white disks and one disk midway through flipping. Bottom row: (7) bright leafy hedge maze with a small arched gate, (8) cheerful toy robot in a sky-blue helmet beside a dark round arcade cartoon bomb with one golden star spark, (9) honey-colored wooden delivery crate with a brass star seal standing on a teal target. Simple silhouettes and clear value separation. No titles, letters, numerals, decorative badges or text, no captions, no cast shadows outside a sticker, no additional objects between cells. All nine stickers must be present in their exact specified grid positions.
```

**tiles.png**

```text
Use case: illustration-story. A single transparent square 3-by-3 GAMEPLAY TILE ATLAS, exactly nine individual game pieces in a uniform three-column, three-row grid. Each square asset centered on its own cell, transparent margin about 12% on all sides, never touching neighbors. Top-down with a subtle bevel on the bottom edge, axis-aligned squares not isometric diamonds, consistent scale. Premium children's woodland picture book, opaque handpainted gouache and cut-paper forms, thick clean dark outlines, soft light from top left, few large simple shapes readable at 26 pixels. In exact reading order: row one: a dense emerald square hedge with rounded leaf clumps and one tiny yellow blossom; a square pale blue-grey stone garden block with moss on its upper corners; a single square terracotta-red breakable brick block with a strong diagonal crack. Row two: a honey wooden square parcel crate with slats and a single large golden five-point STAR seal facing the viewer; an EMPTY flat teal circular landing mat with a prominent outlined ivory star, with no crate or object on it; the same square honey wooden parcel crate now tied with a teal ribbon and a large contrasting ivory CHECKMARK seal for delivery complete. Row three: a friendly small arched garden gate standing wide OPEN with a bright clear doorway and teal roof; the same small arch with CLOSED plum wooden doors and a visible gold padlock; a single large golden key diagonally tilted, with a circular open bow and two simple teeth. No text or numerals, no labels, no layout guides, no props between assets, no opaque backgrounds. All nine assets separated by genuine transparent gutters.
```

**chess.png**

```text
Use case: illustration-story. Produce ONE transparent sprite sheet for a children's chess set, landscape 3:1 ratio. EXACTLY 6 columns by 2 rows, evenly spaced, each piece fully contained in its own equal square cell with generous transparent gutters. FRONT VIEW of unadorned traditional turned wooden Staunton chessmen with a friendly rounded silhouette, hand-painted gouache storybook finish, recognizable at 38 px. A grounded pedestal, subtle bevel, light from upper left, crisp dark contour and matte material. For BOTH ROWS the exact left-to-right order is PAWN (small ball top), KNIGHT (horse head facing left), BISHOP (slit mitre), ROOK (crenellated castle), QUEEN (tall pointed crown), KING (distinct cross on top). Top row SIX warm cream/ivory pieces with umber edges. Bottom row the SAME SIX forms in deep midnight teal with lighter teal edge highlights. One piece in each of the 12 slots, similar scale, centered horizontally, same baseline in every cell. Transparent background, no board, no text, no letters, no labels, no glow, no decorations, no extra pieces.
```

**arcade.png**

```text
Use case: illustration-story. A single transparent landscape GAME CHARACTER SPRITE SHEET, FOUR columns by TWO rows, eight separate fully contained stickers of equal scale, generous empty transparent margins. Whimsical woodland arcade toy maze for a young child, large expressive faces, bold simple silhouettes, hand-cut paper and gouache with clean dark contours, straight-on three-quarter top-down view, bodies compact enough to read at 25 px. Exact grid order: top row (1) adorable blue-helmet toy explorer robot with ivory face, TWO round eyes, blue feet and a gold antenna; (2) its coral-red-helmet partner with red feet and a little ivory stripe; (3) a round plum-purple balloon creature with eyes and a tiny tied knot; (4) a round tangerine striped little creature with eyes and small feet. Bottom row (1) a mint-green springy toy doll critter with a small leaf on its head; (2) a dark violet rounded batlike toy with little pointed ears and yellow eyes; (3) a navy spherical cartoon arcade bomb toy with one short gold wick and one large gold star spark on top; (4) a puffy golden-orange starburst flame, with a cream core, a single contiguous friendly cartoon shape. No titles, no words, no lettering, no board or UI, no extra props. Transparent background, no opaque boxes. Strictly one piece in each of 8 grid cells.
```

**hedge.jpg**

```text
Use case: illustration-story. One square, seamless, edge-to-edge top-down tile of the clipped canopy of a woodland garden hedge for a children's maze game. A flat overhead view of many small, overlapping rounded leaves arranged in soft little clusters. Roughly ten to fourteen leaves across the image. Deep teal-green shadow between leaves, softly sunlit sage and spring green upper surfaces, tactile cut-paper and gouache texture with light from the upper left. Broad calm shapes, medium-dark overall value so a pale sand path is distinct. Seamless all four sides with no vignetting or border; no flowers, fruit, animals, soil, gap, horizon, lettering, or UI. The entire image is foliage.
```

**covers.png（中国象棋格）**

```text
Use case: illustration-story. A single premium picture-book game-menu sticker of two traditional Chinese xiangqi wooden discs on a genuinely transparent background. At the front a pale maple coin in three-quarter view, smoothly beveled with concentric dark charcoal lacquer rings and exactly one large clearly engraved BLACK traditional Chinese character 將, centered. A second warm wooden coin peeks from behind, with a slim red rim but no visible writing. Conventional black general piece. No extra characters, numbers, letters, text or props. Children's gouache and cut-paper toy style, warm upper-left light, simplified crisp dark contours, silhouette legible at 60 pixels, whole stack isolated with a little padding in a square frame.
```

</details>
