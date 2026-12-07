//! Every string the player reads, in Simplified Chinese and English.
//! `scripts/fonts.py` subsets the bundled fonts to the characters in src/.

use crate::nights::App;
use std::sync::atomic::{AtomicBool, Ordering};

static ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn set_english(on: bool) {
    ENGLISH.store(on, Ordering::Relaxed);
}

pub fn english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

/// The string in the current language.
pub fn tr(zh: &'static str, en: &'static str) -> &'static str {
    if english() {
        en
    } else {
        zh
    }
}

pub fn home_name(id: u8) -> &'static str {
    const NAMES: [(&str, &str); 19] = [
        ("赵家", "The Zhaos"),
        ("钱家", "The Qians"),
        ("孙家", "The Suns"),
        ("周家", "The Zhous"),
        ("小卖部", "Corner Shop"),
        ("托尼理发", "Tony's Hair"),
        ("老王面馆", "Wang's Noodles"),
        ("通宵网吧", "Net Café"),
        ("王阿姨家", "Auntie Wang"),
        ("张大爷", "Grandpa Zhang"),
        ("李老师", "Teacher Li"),
        ("奶茶店", "Bubble Tea"),
        ("新婚小两口", "Newlyweds"),
        ("猫咖", "Cat Café"),
        ("夜宵摊", "Night Snacks"),
        ("胖虎家", "Chubby's"),
        ("包子铺", "Bun Shop"),
        ("直播间", "Live Streamer"),
        ("孙子回来了", "Grandson's Back"),
    ];
    let (zh, en) = NAMES[id as usize % NAMES.len()];
    tr(zh, en)
}

/// The label over a home on the street.
pub fn home_short(id: u8) -> &'static str {
    const SHORT: [(&str, &str); 19] = [
        ("赵", "Zhao"),
        ("钱", "Qian"),
        ("孙", "Sun"),
        ("周", "Zhou"),
        ("小卖部", "Shop"),
        ("理发", "Hair"),
        ("面馆", "Noodle"),
        ("网吧", "Net"),
        ("王阿姨", "Wang"),
        ("张大爷", "Zhang"),
        ("李老师", "Li"),
        ("奶茶", "Tea"),
        ("新婚", "Wed"),
        ("猫咖", "Cats"),
        ("夜宵", "Snack"),
        ("胖虎", "Chubby"),
        ("包子", "Buns"),
        ("直播", "Live"),
        ("孙子", "Kid"),
    ];
    let (zh, en) = SHORT[id as usize % SHORT.len()];
    tr(zh, en)
}

/// What a newcomer says at the door.
pub fn home_line(id: u8) -> &'static str {
    match id {
        8 => tr("要烧水泡枸杞", "Needs a kettle for goji tea"),
        9 => tr("就一盏灯，看新闻", "Just a lamp for the news"),
        6 => tr("电磁炉火力全开", "Induction hob, full power"),
        10 => tr("开空调批作业", "Aircon on, grading homework"),
        11 => tr("冰柜一开就不关", "The freezer never sleeps"),
        12 => tr("吹头发准备约会", "Blow-dry for date night"),
        7 => tr("空调全开打通宵", "Aircon blasting, all-nighter"),
        13 => tr("猫主子怕热", "The cats hate the heat"),
        14 => tr("煮饭卖夜宵", "Rice for the night market"),
        15 => tr("烧水泡面", "Kettle for instant noodles"),
        16 => tr("电饭煲蒸包子", "Steaming buns"),
        17 => tr("开着空调直播", "Streaming with the aircon on"),
        18 => tr("孙子回家，开空调", "Grandson's home: aircon on"),
        _ => tr("想接个电", "Would like some power"),
    }
}

/// What someone in the dark shouts.
pub fn complaint(n: usize) -> &'static str {
    const LINES: [(&str, &str); 10] = [
        ("我的电视剧！", "My show!"),
        ("水还没烧开！", "My tea!"),
        ("谁拉的闸？", "Who did that?!"),
        ("我在直播啊！", "I'm LIVE!"),
        ("冰淇淋要化了", "Ice cream!"),
        ("头发吹一半！", "Half dry!"),
        ("猫吓跑了！", "The cats fled!"),
        ("游戏打一半！", "Mid-game!"),
        ("面还没煮好！", "Noodles!"),
        ("黑灯瞎火的", "Pitch dark!"),
    ];
    let (zh, en) = LINES[n % LINES.len()];
    tr(zh, en)
}

pub fn line_name(id: u8) -> &'static str {
    match id {
        0 => tr("槐树街", "Locust Ln"),
        1 => tr("河边街", "Riverside"),
        _ => tr("新村路", "New Village"),
    }
}

pub fn app_name(app: App) -> &'static str {
    match app {
        App::Basics => tr("灯、电视、冰箱", "Lights, TV, fridge"),
        App::ShopBasics => tr("灯和冰柜", "Lights & freezer"),
        App::Lights => tr("灯和电视", "Lights & TV"),
        App::Fridge => tr("冰柜", "Freezer"),
        App::RiceCooker => tr("电饭煲", "Rice cooker"),
        App::Hairdryer => tr("吹风机", "Hairdryer"),
        App::Aircon => tr("空调", "Aircon"),
        App::Kettle => tr("电水壶", "Kettle"),
        App::Heater => tr("电暖器", "Heater"),
        App::Induction => tr("电磁炉", "Induction hob"),
        App::WaterHeater => tr("热水器", "Water heater"),
        App::Other(_) => tr("电器", "Appliance"),
    }
}

pub fn night_title(n: u8) -> &'static str {
    match n {
        1 => tr("第一晚　烧水的时间", "Night 1 · Kettle Time"),
        2 => tr("第二晚　看铭牌", "Night 2 · Read the Label"),
        _ => tr("第三晚　大一号的空开", "Night 3 · A Bigger Breaker"),
    }
}

pub fn night_tip(n: u8) -> &'static str {
    match n {
        1 => tr(
            "住户牌上写着每样电器的电流。看清晚点才开的大电器，别只看现在的电表。",
            "Each card lists every appliance's amps. Mind the big ones that switch on later, not just the meter now.",
        ),
        2 => tr(
            "住户牌只写瓦数。电流 = 功率 ÷ 220 V：1100 W 就是 5 A。新村路 20:00 才通电。",
            "Cards show watts only. Amps = watts ÷ 220 V: 1100 W is 5 A. New Village opens at 20:00.",
        ),
        _ => tr(
            "按 X 能换空开。但空开不能比电线能扛的更大，不然电线会发烫冒烟！",
            "X swaps a breaker. But a breaker bigger than its wire can carry lets the wire cook!",
        ),
    }
}

pub fn night_short(n: u8) -> &'static str {
    match n {
        1 => tr("第一晚", "Night 1"),
        2 => tr("第二晚", "Night 2"),
        _ => tr("第三晚", "Night 3"),
    }
}
pub fn knock() -> &'static str {
    tr("咚咚咚！", "Knock knock!")
}
pub fn verdict_trip(clock: &str, amps: &str) -> String {
    if english() {
        format!("Trips at {clock}! {amps}A")
    } else {
        format!("{clock} 跳闸！{amps}A")
    }
}
pub fn verdict_hot(clock: &str, amps: &str) -> String {
    if english() {
        format!("Wire cooks at {clock}! {amps}A")
    } else {
        format!("{clock} 电线发烫！{amps}A")
    }
}
pub fn verdict_ok(amps: &str) -> String {
    if english() {
        format!("Holds! Peak {amps}A")
    } else {
        format!("扛得住！最高 {amps}A")
    }
}
pub fn heater_at(clock: &str) -> String {
    if english() {
        format!("Heater at {clock}!")
    } else {
        format!("{clock} 电暖器！")
    }
}
pub fn wire_it() -> &'static str {
    tr("接上", "wire")
}
pub fn decline_word() -> &'static str {
    tr("婉拒", "decline")
}
pub fn pick_street() -> &'static str {
    tr("选街", "street")
}
pub fn swap_breaker() -> &'static str {
    tr("换空开", "breaker")
}
pub fn show_tip() -> &'static str {
    tr("提示", "tip")
}
pub fn goodwill() -> &'static str {
    tr("口碑", "Goodwill")
}
pub fn next_up() -> &'static str {
    tr("下一位", "Next")
}
pub fn nobody_left() -> &'static str {
    tr("今晚没人再来了", "No more newcomers")
}
pub fn all_night() -> &'static str {
    tr("整晚", "all night")
}
pub fn opens_label(clock: &str) -> String {
    if english() {
        format!("Live at {clock}")
    } else {
        format!("{clock} 通电")
    }
}
pub fn volts_hint() -> &'static str {
    tr("220 V 时 1100 W = 5 A", "At 220 V, 1100 W = 5 A")
}

pub fn refused_closed() -> &'static str {
    tr("这条线还没通电", "That line isn't live yet")
}
pub fn refused_waiting() -> &'static str {
    tr("门口还有人等着接电", "Someone's still at the door")
}
pub fn refused_locked() -> &'static str {
    tr("今晚不能换空开", "No breaker swaps tonight")
}

pub fn snap() -> &'static str {
    tr("啪！", "SNAP!")
}
/// The word in the burst on a "why" card.
pub fn burst(trip: bool, smoke: bool) -> &'static str {
    match (trip, smoke) {
        (true, _) => tr("啪！", "POP"),
        (_, true) => tr("糊！", "!!"),
        _ => tr("烫！", "HOT"),
    }
}
pub fn tripped(line: &str) -> String {
    if english() {
        format!("{line} tripped!")
    } else {
        format!("{line}跳闸了！")
    }
}
pub fn hot(line: &str) -> String {
    if english() {
        format!("{line}'s wire is cooking!")
    } else {
        format!("{line}的电线发烫了！")
    }
}
pub fn smoke(line: &str) -> String {
    if english() {
        format!("{line} is smoking!")
    } else {
        format!("{line}冒烟了！")
    }
}
pub fn over_breaker(rating: &str) -> String {
    if english() {
        format!("over the {rating} A breaker")
    } else {
        format!("超过空开 {rating} A")
    }
}
pub fn over_wire(iz: &str, rating: &str) -> String {
    if english() {
        format!("over what the wire carries ({iz} A), yet the {rating} A breaker held")
    } else {
        format!("超过电线能扛的 {iz} A，空开 {rating} A 却没跳")
    }
}
pub fn goodwill_lost(n: i32) -> String {
    if english() {
        format!("{n} homes in the dark: goodwill -{n}")
    } else {
        format!("{n} 户黑了半小时：口碑 -{n}")
    }
}
pub fn one_more_half_hour() -> &'static str {
    tr("再烫半小时就要冒烟了。", "Another half hour and it smokes.")
}
pub fn smoke_lesson() -> &'static str {
    tr(
        "电线连着超载了一个小时。空开要比电线能扛的小，跳闸才救得了它。",
        "The wire was overloaded for an hour. A breaker smaller than the wire's limit trips before it cooks.",
    )
}
pub fn already_on() -> &'static str {
    tr("原来在用", "Already on")
}
pub fn heater_someone() -> &'static str {
    tr("有人的电暖器", "Someone's heater")
}
pub fn carry_on() -> &'static str {
    tr("继续", "carry on")
}
pub fn opened(line: &str) -> String {
    if english() {
        format!("{line} is live!")
    } else {
        format!("{line}通电了！")
    }
}
pub fn breaker_set(line: &str, rating: &str) -> String {
    if english() {
        format!("{line}: {rating} A breaker from the next half hour")
    } else {
        format!("{line}换成 {rating} A 空开，下半小时生效")
    }
}
pub fn electrician_resets() -> &'static str {
    tr("电工合上了空开", "The electrician resets the breaker")
}

// ---- Screens --------------------------------------------------------------

pub fn subtitle() -> &'static str {
    tr("老街夜班电工", "Night electrician on the old street")
}
pub fn start_shift() -> &'static str {
    tr("开始值班", "Start shift")
}
pub fn language() -> &'static str {
    tr("English", "中文")
}
pub fn choose_night() -> &'static str {
    tr("选一晚", "Pick a night")
}
pub fn locked_night() -> &'static str {
    tr("先过上一晚", "Clear the night before")
}
pub fn back() -> &'static str {
    tr("返回", "back")
}
pub fn resume() -> &'static str {
    tr("继续", "Resume")
}
pub fn restart() -> &'static str {
    tr("重来这一晚", "Restart night")
}
pub fn to_title() -> &'static str {
    tr("回标题", "Title screen")
}
pub fn paused() -> &'static str {
    tr("暂停", "Paused")
}
pub fn next_night() -> &'static str {
    tr("下一晚", "Next night")
}
pub fn retry() -> &'static str {
    tr("再来一次", "Try again")
}
pub fn nights_menu() -> &'static str {
    tr("选关", "Nights")
}
pub fn stamp(stars: u8, smoke: bool) -> &'static str {
    match (stars, smoke) {
        (_, true) => tr("冒烟了", "SMOKE!"),
        (3, _) => tr("全街通明", "ALL LIT"),
        (2, _) => tr("灯都亮着", "LIGHTS ON"),
        (1, _) => tr("熬到午夜", "MADE IT"),
        _ => tr("被骂下岗", "FIRED"),
    }
}
pub fn quip(stars: u8, smoke: bool) -> &'static str {
    match (stars, smoke) {
        (_, true) => {
            tr("消防员叔叔来了。下次别给细电线装大空开。", "Here come the firefighters. No big breakers on thin wires.")
        }
        (3, _) => tr("大爷大妈都夸你是靠谱电工！", "The grannies say you're a keeper!"),
        (2, _) => tr("灯是亮了，可有户人家被你劝回去了。", "Lights on, but someone went home in the dark."),
        (1, _) => tr("大家骂骂咧咧地睡了。", "Everyone went to bed grumbling."),
        _ => tr("口碑见底，站长让你明天别来了。", "Goodwill ran dry. Don't come in tomorrow."),
    }
}
pub fn trips_label() -> &'static str {
    tr("跳闸", "Trips")
}
pub fn hot_label() -> &'static str {
    tr("电线发烫", "Hot wires")
}
pub fn declined_label() -> &'static str {
    tr("婉拒", "Declined")
}
pub fn bulb_says() -> &'static str {
    tr("别让我灭！", "Don't let me go out!")
}
pub fn wire_short(iz: &str) -> String {
    if english() {
        format!("wire {iz}A")
    } else {
        format!("线 {iz}A")
    }
}
pub fn from_time(clock: &str) -> String {
    if english() {
        format!("from {clock}")
    } else {
        format!("{clock} 起")
    }
}
pub fn choose() -> &'static str {
    tr("选择", "choose")
}
pub fn confirm() -> &'static str {
    tr("确定", "OK")
}
pub fn lang_switch() -> &'static str {
    "中文/English"
}
pub fn pause_label() -> &'static str {
    tr("暂停", "pause")
}
pub fn smoke_short() -> &'static str {
    tr("冒烟", "SMOKE")
}
pub fn tripped_short() -> &'static str {
    tr("跳闸", "TRIP")
}
pub fn next_half_hour() -> &'static str {
    tr("拨到下半小时", "next half hour")
}
pub fn about_sim() -> &'static str {
    tr(
        "游戏简化：电器按 220 V 纯电阻算，超过额定就立刻跳闸。",
        "Simplified: resistive loads at 220 V; breakers trip the moment they're exceeded.",
    )
}
