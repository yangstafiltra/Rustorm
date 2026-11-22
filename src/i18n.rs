use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    En,
    Zh,
}

impl Lang {
    pub fn toggle(self) -> Self {
        match self {
            Lang::En => Lang::Zh,
            Lang::Zh => Lang::En,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Lang::En => "EN",
            Lang::Zh => "中文",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "en" | "english" => Some(Lang::En),
            "zh" | "cn" | "chinese" | "中文" => Some(Lang::Zh),
            _ => None,
        }
    }
}

/// Translate a stable English key. Unknown keys fall back to English.
pub fn t(lang: Lang, key: &'static str) -> &'static str {
    if lang == Lang::En {
        return key;
    }
    match key {
        // panels
        "NOW" => "此刻",
        "STAGE" => "舞台",
        "DETAILS" => "详情",
        "CURRENT CONDITIONS" => "当前天气",
        "7-DAY OUTLOOK" => "七日展望",
        "CITY BOARD" => "城市板",
        "SETTINGS" => "设置",
        "HELP" => "帮助",
        "ADD CITY" => "添加城市",
        // header
        "WEATHER STATION" => "气象站",
        "LIVE" => "实时",
        "STALE" => "缓存",
        "OFFLINE" => "离线",
        "RETRY" => "重试",
        "VIEWING NOW" => "正在观看",
        "VIEWING" => "观看",
        // now
        "FEELS" => "体感",
        "WEATHER" => "天气",
        "TOGGLE CURVE / DATA" => "切换曲线/数据",
        "CLR" => "晴",
        "PTLY" => "多云",
        "OVC" => "阴",
        "DRZL" => "毛毛雨",
        "FRZR" => "冻雨",
        "SHWR" => "阵雨",
        "TSTM" => "雷暴",
        "UNK" => "未知",
        "H" => "高",
        "L" => "低",
        "HUM" => "湿度",
        "WIND" => "风",
        "GUSTS" => "阵风",
        "GUST" => "阵风",
        "DIR" => "风向",
        "PROB" => "概率",
        "MM" => "毫米",
        "CLOUD" => "云量",
        "slide" => "切页",
        "present" => "演示",
        "STOP" => "停止",
        "settings" => "设置",
        "board" => "城市板",
        "add" => "添加",
        "help" => "帮助",
        "quit" => "退出",
        "refresh" => "刷新",
        "AQI" => "空气",
        "PM2.5" => "PM2.5",
        "PM10" => "PM10",
        "VIS" => "能见度",
        "PRESS" => "气压",
        "UV" => "紫外线",
        "SUN" => "日出日落",
        "SUNSHINE" => "日照",
        "MOON" => "月相",
        "RAIN" => "降水",
        "TEMP" => "温度",
        "AIR" => "空气",
        "AIR QUALITY OFF" => "空气质量已关闭",
        "TURN IT ON IN SETTINGS" => "在设置中开启 · s",
        "OFF" => "关闭",
        "CLEAR" => "晴",
        "PARTLY CLOUDY" => "多云",
        "OVERCAST" => "阴",
        "FOG" => "雾",
        "DRIZZLE" => "毛毛雨",
        "FREEZING RAIN" => "冻雨",
        "SNOW" => "雪",
        "SHOWERS" => "阵雨",
        "THUNDERSTORM" => "雷暴",
        "UNKNOWN" => "未知",
        // aqi
        "GOOD" => "优",
        "MODERATE" => "良",
        "SENSITIVE" => "敏感人群",
        "UNHEALTHY" => "不健康",
        "VERY UNHEALTHY" => "非常不健康",
        "HAZARDOUS" => "危险",
        "SENS" => "敏感",
        "UNHLTHY" => "不健康",
        "VERY BAD" => "很差",
        "HAZARD" => "危险",
        "N/A" => "无",
        // directions
        "FROM" => "来自",
        "Bft" => "蒲福",
        "STEADY" => "稳定",
        "RISING" => "上升",
        "FALLING" => "下降",
        "LOW" => "低",
        "HIGH" => "高",
        "EXTREME" => "极高",
        // weekdays
        "MON" => "周一",
        "TUE" => "周二",
        "WED" => "周三",
        "THU" => "周四",
        "FRI" => "周五",
        "SAT" => "周六",
        "TODAY" => "今天",
        // stages
        "24H TEMPERATURE" => "24小时温度",
        "24H RAIN" => "24小时降水",
        "24H WIND" => "24小时风",
        "24H WIND DIRECTION" => "24小时风向",
        "COMPASS" => "罗盘",
        "F BARB POINTS TO SOURCE" => "F 形风羽指向来风方向",
        "HOURS BY DIRECTION" => "各向小时数",
        "HOURS SHOWN" => "有数据小时",
        "SPEED" => "风速",
        "AIR & WIND" => "空气与风",
        "SKY & LIGHT" => "天空与光",
        "READOUT" => "读数",
        "MOON PHASE" => "月相",
        "SUN ARC" => "日照弧",
        "24H AIR QUALITY" => "24小时空气",
        "24H UV INDEX" => "24小时紫外线",
        "24H VISIBILITY" => "24小时能见度",
        "24H PRESSURE" => "24小时气压",
        "RANGE" => "温差",
        "AVERAGE TEMPERATURE ACROSS THE WEEK" => "一周平均温度",
        "UV LOW" => "低",
        "UV MODERATE" => "中等",
        "UV HIGH" => "高",
        "UV EXTREME" => "极高",
        "7-DAY TEMPERATURE" => "七日温度",
        "WEEK" => "周曲线",
        // numbers view
        "CURVE" => "曲线",
        "NUMBERS" => "数字",
        "TIME" => "时间",
        "OUTLOOK" => "展望",
        "DAY" => "日",
        "TOTAL" => "累计",
        "DOMINANT" => "主导",
        "AVG" => "均温",
        "MIN" => "最低",
        "MAX" => "最高",
        "MOONRISE" => "月出",
        "MOONSET" => "月落",
        "NEXT FULL MOON" => "下次满月",
        "DISTANCE" => "地月距离",
        "PHASE" => "相位",
        "TEMP amber · FEELS cyan · [ ] hour · TAB · p" => {
            "温度琥珀 · 体感青色 · [ ] 小时 · TAB · p"
        }
        "ILLUMINATED" => "照明",
        "MOON AGE" => "月龄",
        "NEW MOON" => "新月",
        "WAXING CRESCENT" => "娥眉月",
        "FIRST QUARTER" => "上弦月",
        "WAXING GIBBOUS" => "盈凸月",
        "FULL MOON" => "满月",
        "WANING GIBBOUS" => "亏凸月",
        "LAST QUARTER" => "下弦月",
        "WANING CRESCENT" => "残月",
        "WAXING" => "盈",
        "WANING" => "亏",
        "PRESENT" => "演示",
        "PRESENT OFF" => "演示结束",
        "ACQUIRING SATELLITE" => "正在连接卫星",
        "DAYLIGHT" => "白昼",
        "NOON" => "正午",
        "ELEV" => "高度",
        "PEAK" => "峰值",
        "NEXT NEW" => "下次新月",
        "NEXT FULL" => "下次满月",
        "ELAPSED" => "已过",
        "NIGHT" => "夜晚",
        "SUNRISE" => "日出",
        "SUNSET" => "日落",
        "POLAR DAY" => "极昼",
        "POLAR NIGHT" => "极夜",
        // greetings
        "GOOD MORNING" => "早上好",
        "GOOD AFTERNOON" => "下午好",
        "GOOD EVENING" => "晚上好",
        "GOOD NIGHT" => "夜深了",
        // settings
        "Language" => "语言",
        "Units" => "单位",
        "Weather provider" => "天气数据源",
        "Air quality" => "空气质量",
        "Animations" => "动画",
        "Presentation speed" => "演示速度",
        "Details rotation" => "详情轮播",
        "Refresh interval" => "刷新间隔",
        "ASCII mode" => "纯 ASCII",
        "Manage cities" => "管理城市",
        "Metric" => "公制",
        "Imperial" => "英制",
        "On" => "开",
        "Off" => "关",
        "seconds" => "秒",
        "minutes" => "分钟",
        "KEY REQUIRED" => "需要密钥",
        "ENTER/Space change · ESC close" => "回车/空格 修改 · ESC 关闭",
        // city board
        "active" => "当前",
        "local time" => "当地时间",
        "no data yet" => "暂无数据",
        "↑/↓ select · ENTER view · a add city · g geolocate · ESC close" => {
            "↑/↓ 选择 · 回车 查看 · a 添加城市 · g 定位 · ESC 关闭"
        }
        "MY LOCATION" => "我的位置",
        // search
        "Type a city, ENTER to search, ESC to cancel" => "输入城市，回车搜索，ESC 取消",
        "Searching…" => "搜索中…",
        "No matches" => "没有结果",
        "↑/↓ select · ENTER add/open · ESC cancel" => "↑/↓ 选择 · 回车 添加/打开 · ESC 取消",
        "saved" => "已添加",
        // help
        "KEYS" => "按键",
        "DATA" => "数据",
        "QUIT" => "退出",
        "REFRESH" => "刷新",
        "LANGUAGE" => "语言",
        "PROVIDER" => "数据源",
        "STAGE NEXT/PREV" => "舞台 下/上",
        "PREV/NEXT STAGE" => "上/下一个舞台",
        "PICK STAGE" => "直接选舞台",
        "PICK STAGE 1–10" => "直接选舞台 1–10",
        "PICK STAGE 11–20" => "直接选舞台 11–20",
        "PICK CITY" => "直接选城市",
        "PREV/NEXT DAY" => "上/下一天",
        "HOUR CURSOR" => "小时游标",
        "HOUR / DAY CURSOR" => "小时/日期游标",
        "BACK TO NOW" => "回到现在",
        "ANIMATIONS" => "动画",
        "DEMO" => "演示",
        "UNITS" => "单位",
        "GEOLOCATE" => "定位",
        "NEXT/PREV CITY" => "下/上一个城市",
        "DATA CREDIT" => "数据署名",
        "Open-Meteo · CC BY 4.0" => "Open-Meteo · CC BY 4.0",
        "MET Norway · CC BY 4.0" => "MET Norway · CC BY 4.0",
        "Demo data · generated locally" => "演示数据 · 本地生成",
        "AQI is US EPA scale. Model values can differ from local agencies." => {
            "AQI 为美国 EPA 标准。模型值可能与当地发布值不同。"
        }
        // errors
        "network error" => "网络错误",
        "timeout" => "超时",
        "no results" => "没有结果",
        "location failed" => "定位失败",
        "no cached data" => "没有缓存数据",
        "loading" => "加载中",
        _ => key,
    }
}

/// Short month name for the moon calendar header.
pub fn month_name(lang: Lang, month: u32) -> &'static str {
    let en = [
        "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
    ];
    let zh = [
        "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
    ];
    let idx = month.saturating_sub(1) as usize;
    match lang {
        Lang::En => en.get(idx).copied().unwrap_or(""),
        Lang::Zh => zh.get(idx).copied().unwrap_or(""),
    }
}

/// One-cell weekday initial for the calendar grid header.
pub fn weekday_initial(lang: Lang, key: &'static str) -> &'static str {
    match lang {
        Lang::En => match key {
            "MONDAY" => "M",
            "TUESDAY" => "T",
            "WEDNESDAY" => "W",
            "THURSDAY" => "T",
            "FRIDAY" => "F",
            "SATURDAY" => "S",
            "SUNDAY" => "S",
            _ => "?",
        },
        Lang::Zh => match key {
            "MONDAY" => "一",
            "TUESDAY" => "二",
            "WEDNESDAY" => "三",
            "THURSDAY" => "四",
            "FRIDAY" => "五",
            "SATURDAY" => "六",
            "SUNDAY" => "日",
            _ => "?",
        },
    }
}

pub fn weekday(lang: Lang, key: &'static str) -> &'static str {
    match lang {
        Lang::En => match key {
            "MONDAY" => "MON",
            "TUESDAY" => "TUE",
            "WEDNESDAY" => "WED",
            "THURSDAY" => "THU",
            "FRIDAY" => "FRI",
            "SATURDAY" => "SAT",
            "SUNDAY" => "SUN",
            _ => key,
        },
        Lang::Zh => match key {
            "MONDAY" => "周一",
            "TUESDAY" => "周二",
            "WEDNESDAY" => "周三",
            "THURSDAY" => "周四",
            "FRIDAY" => "周五",
            "SATURDAY" => "周六",
            "SUNDAY" => "周日",
            _ => key,
        },
    }
}
