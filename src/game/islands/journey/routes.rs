//! 每行从左到右是一条独立路线。m 为土地庙，h 为藏在高处的宝箱。
//! = 断桥，~ 浮云，! 喷泉，p 桃台，e/v/b/d/f 分别是巡兵、飞蝠、冲锋兽、龙和狐。
//! 星号采莲，c 破笼，o 敲钟，E 讨伐，r 沙漏，T 章末首领。
//! a 弹跳花，u 气泡柱，w 沙流，i 真假灯，l 熔岩潮，z 雷阵。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Quest {
    Lotus,
    Rescue,
    Bells,
    Hunt,
    Race,
    Boss,
}

impl Quest {
    pub fn goal(self) -> &'static str {
        match self {
            Self::Lotus => "采齐金莲",
            Self::Rescue => "破笼救猴",
            Self::Bells => "挥棒敲钟",
            Self::Hunt => "击败旗手",
            Self::Race => "限时过关",
            Self::Boss => "击败首领",
        }
    }
}

pub struct Route {
    pub name: &'static str,
    pub story: &'static str,
    pub map: &'static str,
    pub quest: Quest,
}

impl Route {
    const fn new(name: &'static str, story: &'static str, map: &'static str, quest: Quest) -> Self {
        Self {
            name,
            story,
            map,
            quest,
        }
    }
}

pub const ENDINGS: [&str; 36] = [
    "墨迹指向水帘洞",
    "暗号是莲塘钟声",
    "白龙马踏莲而来",
    "师父脱险了",
    "路引落在瀑布下",
    "赤鬃献上海图",
    "巡海夜叉开了门",
    "海草散开，沉船现身",
    "莲灯照出宴帖",
    "小猴带回龙鳞",
    "渔船平安入港",
    "龙君借出定海珠",
    "驼队认出了灯火",
    "回声指向绿洲",
    "清泉送到城下",
    "国王取回了印信",
    "壁画中飞出金羽",
    "黄风散，月路开",
    "水中真月重现",
    "桥下小猴平安了",
    "荒村重燃灯火",
    "萤火点亮渡口",
    "纸灯飞向雪山",
    "白狐赠了避火符",
    "药草送到了山下",
    "石窟找到了扇骨",
    "熔晶铸成新扇",
    "雷雨没追上你",
    "芭蕉扇蓄满了风",
    "牛王收锤，火焰平",
    "文牒盖上金印",
    "钟声传到桃园",
    "小猴加入搬经队",
    "星河重新流动",
    "金莲铺成登天路",
    "经卷归来，六境太平",
];

pub const WORLDS: [&str; 6] = ["花果山", "东海", "流沙国", "月影林", "火焰山", "云上灵山"];
pub const LORDS: [&str; 6] = [
    "赤鬃先锋",
    "潮汐龙君",
    "黄风翼王",
    "九尾幻姬",
    "烈焰牛王",
    "金角天将",
];
pub const BOSS_ART: [usize; 6] = [6, 7, 5, 9, 8, 4];

use Quest::*;
pub static ROUTES: [Route; 36] = [
    Route::new(
        "桃林失帖",
        "取经路引被风吹散，金莲上还留着墨迹。",
        "..*e.phma~=p.*.e..",
        Lotus,
    ),
    Route::new(
        "水帘密信",
        "洞里传来求救声！砸开木笼，听小猴说出暗号。",
        "..c.vh~mpa=c~e.ec=p..",
        Rescue,
    ),
    Route::new(
        "莲塘渡口",
        "白龙马认得莲塘钟声，跳上莲台去叫醒它。",
        "..o~e~ohmao~a=vo~v~o..",
        Bells,
    ),
    Route::new(
        "松门夺旗",
        "赤鬃的旗手拦住师父，把他们赶出山门。",
        "..Eph=v.mva=eEpbE!pE..",
        Hunt,
    ),
    Route::new(
        "云海追风",
        "路引正往山外飘，捡沙漏延长追赶时间！",
        "..r=ph~v=ma=r~a=r~r=e~..",
        Race,
    ),
    Route::new(
        "瀑布后的蹄声",
        "赤鬃先锋冲下山坡，跳过冲锋再回身反击。",
        "..b!hp=emvpa=~ep~p..T...",
        Boss,
    ),
    Route::new(
        "借道水晶宫",
        "龙宫浮力大，借水流跃起，敲醒巡海铜钟。",
        "..o~vho=mu~o=u~od~o..",
        Bells,
    ),
    Route::new(
        "海草迷阵",
        "海草里藏着龙君的探子，认准头顶的红旗。",
        "..vE~p!mupv~EuhdE~vE..",
        Hunt,
    ),
    Route::new(
        "沉船金莲",
        "沉船的裂口通向海眼，找齐水下的莲灯。",
        "..*d=*~md~u*=uphv*!=*p..",
        Lotus,
    ),
    Route::new(
        "夜宴逃席",
        "宴席竟是水牢！挥棒放出替我们赴宴的小猴。",
        "..c~dphc!mc~dup=uc=v~ce..",
        Rescue,
    ),
    Route::new(
        "逆浪归帆",
        "巨浪要吞没渔船，赶在潮头前把船引回岸。",
        "..=r~vd=hpmur=~ur=v~!r=~r..",
        Race,
    ),
    Route::new(
        "定海之约",
        "龙君用潮汐试探真心，迎着水弹挥棒反击。",
        "..d~v~!hpmu~d!pu=e..T...",
        Boss,
    ),
    Route::new(
        "驼铃断处",
        "沙暴中驼队走散，点亮金莲为他们引路。",
        "..*b!~*hmw~*=wp=v*e~*..",
        Lotus,
    ),
    Route::new(
        "石拱长廊",
        "峡谷在风里哀鸣，越过缺口敲钟辨出方向。",
        "..o=~!o=hmo=w!~op~vop=o..",
        Bells,
    ),
    Route::new(
        "绿洲送水",
        "井水刚装满，快送到城门外的驼队手里！",
        "..r~eb=r!mwr~w=r!hv=p~r=..",
        Race,
    ),
    Route::new(
        "风沙夺印",
        "有人冒充国王征税，击退持旗妖兵夺回印信。",
        "..E!b~EhpmEwp=wbpd=E!vE..",
        Hunt,
    ),
    Route::new(
        "壁画里的猴儿",
        "墙上画着会动的笼子！救出被画笔封住的小猴。",
        "..c!v=ch~mwv~cwp=cec!d~c..",
        Rescue,
    ),
    Route::new(
        "黄风之眼",
        "翼王在空中掀起沙暴，跃起追击，别错过落地时机。",
        "..v!b=h~mwv!~wp=pv..T...",
        Boss,
    ),
    Route::new(
        "竹林问月",
        "林里有两个月亮。赶走红旗幻影，找出真月。",
        "..Efv~hpEmiEf=ip!Ef~pE..",
        Hunt,
    ),
    Route::new(
        "雾桥寻友",
        "师父听见桥下有人喊救命，先破笼再去追狐。",
        "..c=f~!chmic~fip=c~cv=f.c..",
        Rescue,
    ),
    Route::new(
        "空村更鼓",
        "荒村灯火全灭，敲响沿途旧钟引乡亲回家。",
        "..ofo!ph=mvoif~io~ob~!o..",
        Bells,
    ),
    Route::new(
        "萤火菌径",
        "荧光小径忽明忽暗，跟紧引路的萤火。",
        "..r!~vh=r~mir=fipv~rf!p=r~..",
        Race,
    ),
    Route::new(
        "纸灯还愿",
        "水面漂来一封许愿信，替写信人摘下河上金莲。",
        "..*~*f=phmi*~fip*!*!v*~f*..",
        Lotus,
    ),
    Route::new(
        "雪夜真假身",
        "九尾幻姬能在脚下落咒。红圈亮起就换位置！",
        "..f=ve~h!mi~fipve=fp..T...",
        Boss,
    ),
    Route::new(
        "火山脚下",
        "地火冲上云端，趁熄灭时帮土地救出采药猴。",
        "..c!ech!pml~cplcb~c!dc..",
        Rescue,
    ),
    Route::new(
        "石佛夕照",
        "石窟藏着芭蕉扇的线索，先击退守窟旗手。",
        "..E!~Eb!phmlEp~lbEEf=E!E..",
        Hunt,
    ),
    Route::new(
        "熔晶取火",
        "扇骨碎了！用熔晶深处的火莲重新锻造。",
        "..*!~*bdh!m*lvpl~*~*=v*!*..",
        Lotus,
    ),
    Route::new(
        "铁索惊雷",
        "雷雨在追着铁桥跑。别停脚，带扇骨穿过雷区。",
        "..r=!~b=hr!mrl~=lr~p~r=vd!r..",
        Race,
    ),
    Route::new(
        "芭蕉借风",
        "铜钟一响，风就转向。收齐沿途的风再去灭火。",
        "..o!o~vf=o!mlo!~lpohbop!o..",
        Bells,
    ),
    Route::new(
        "牛王踏焰",
        "牛王重踏会震出火浪。起跳避开，落地时出棒。",
        "..b!vh=bp!ml~dp!le~p~..T...",
        Boss,
    ),
    Route::new(
        "南天门外",
        "天门只开一炷香，穿过云桥送达通关文牒。",
        "..r~v=hr~!mz~r=z~r=rd~p=r~..",
        Race,
    ),
    Route::new(
        "玉柱回声",
        "云上响起故乡的钟声，踩着浮云逐一应答。",
        "..o~!o=vh~omzo~!zp=o=fo~bo..",
        Bells,
    ),
    Route::new(
        "蟠桃园的客人",
        "偷桃的小猴自愿去搬经书，先把他们放出来。",
        "..c~cv!hc=mczv~cpz~~cdp~!c..",
        Rescue,
    ),
    Route::new(
        "星河摆渡",
        "群星被妖兵截走，夺下所有妖旗让星河重新流动。",
        "..E~dE!ph=EmzE~zp=dEv~Ef!E..",
        Hunt,
    ),
    Route::new(
        "浮屠花雨",
        "每朵金莲都记着一程路，收齐这一路的回忆。",
        "..*~*!d*h~mz*~f*zp~*=*!*vf~*..",
        Lotus,
    ),
    Route::new(
        "灵山归卷",
        "金角天将借来五境妖术。闯过最后一阵，送经归家！",
        "..ev~b!h=d~mz~vep=z!pfp..T...",
        Boss,
    ),
];
