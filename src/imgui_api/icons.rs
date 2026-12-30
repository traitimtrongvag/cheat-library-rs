//! Font Awesome Free 7.2.0 Solid icon codepoints and Brands glyph ranges.
//! Fonticons, Inc.; icons are licensed under CC BY 4.0. See the accompanying font license notice.

pub fn icon_from_codepoint(codepoint: u32) -> Option<char> {
    if codepoint == 0 || codepoint > u16::MAX as u32 {
        return None;
    }
    char::from_u32(codepoint)
}

pub mod fa7 {
    pub const SOLID_GLYPH_RANGES: &[(u16, u16)] = &[
        (0x0021, 0x0021),
        (0x0023, 0x0025),
        (0x002A, 0x002B),
        (0x0030, 0x0039),
        (0x003C, 0x005A),
        (0xE005, 0xE006),
        (0xE00D, 0xE00D),
        (0xE012, 0xE012),
        (0xE03F, 0xE041),
        (0xE059, 0xE05E),
        (0xE060, 0xE076),
        (0xE085, 0xE086),
        (0xE097, 0xE098),
        (0xE09A, 0xE09A),
        (0xE0A9, 0xE0A9),
        (0xE0AC, 0xE0AC),
        (0xE0B4, 0xE0B4),
        (0xE0B7, 0xE0B7),
        (0xE0BB, 0xE0BB),
        (0xE0D8, 0xE0D8),
        (0xE0DF, 0xE0DF),
        (0xE0E3, 0xE0E4),
        (0xE131, 0xE131),
        (0xE135, 0xE135),
        (0xE139, 0xE13C),
        (0xE140, 0xE140),
        (0xE152, 0xE152),
        (0xE163, 0xE163),
        (0xE169, 0xE169),
        (0xE16D, 0xE16D),
        (0xE17B, 0xE17B),
        (0xE184, 0xE185),
        (0xE18F, 0xE18F),
        (0xE19A, 0xE19B),
        (0xE1A8, 0xE1A8),
        (0xE1B0, 0xE1B0),
        (0xE1BC, 0xE1BC),
        (0xE1C4, 0xE1C4),
        (0xE1C8, 0xE1C8),
        (0xE1D3, 0xE1D3),
        (0xE1D5, 0xE1D5),
        (0xE1D7, 0xE1D7),
        (0xE1ED, 0xE1ED),
        (0xE1F3, 0xE1F3),
        (0xE1F6, 0xE1F6),
        (0xE1FE, 0xE1FE),
        (0xE209, 0xE209),
        (0xE221, 0xE222),
        (0xE22D, 0xE22D),
        (0xE23D, 0xE23D),
        (0xE289, 0xE289),
        (0xE29C, 0xE29C),
        (0xE2B7, 0xE2B7),
        (0xE2BB, 0xE2BB),
        (0xE2C5, 0xE2C5),
        (0xE2CA, 0xE2CA),
        (0xE2CD, 0xE2CE),
        (0xE2E6, 0xE2E6),
        (0xE2EB, 0xE2EB),
        (0xE31E, 0xE31E),
        (0xE3AF, 0xE3AF),
        (0xE3B1, 0xE3B2),
        (0xE3F5, 0xE3F5),
        (0xE43C, 0xE43C),
        (0xE445, 0xE445),
        (0xE447, 0xE448),
        (0xE46C, 0xE46C),
        (0xE473, 0xE473),
        (0xE476, 0xE477),
        (0xE47A, 0xE47B),
        (0xE490, 0xE490),
        (0xE494, 0xE494),
        (0xE4A5, 0xE4A5),
        (0xE4A8, 0xE4AD),
        (0xE4AF, 0xE4B0),
        (0xE4B3, 0xE4B3),
        (0xE4B5, 0xE4CC),
        (0xE4CE, 0xE4DE),
        (0xE4E0, 0xE4E6),
        (0xE4E8, 0xE4EB),
        (0xE4ED, 0xE4ED),
        (0xE4EF, 0xE503),
        (0xE507, 0xE525),
        (0xE527, 0xE52F),
        (0xE532, 0xE54F),
        (0xE551, 0xE558),
        (0xE55A, 0xE56F),
        (0xE571, 0xE574),
        (0xE576, 0xE587),
        (0xE589, 0xE58F),
        (0xE591, 0xE59A),
        (0xE59C, 0xE59D),
        (0xE5A0, 0xE5A1),
        (0xE5A9, 0xE5AA),
        (0xE5AF, 0xE5AF),
        (0xE5B4, 0xE5B4),
        (0xE678, 0xE678),
        (0xE67A, 0xE67A),
        (0xE682, 0xE682),
        (0xE68F, 0xE68F),
        (0xE691, 0xE691),
        (0xE695, 0xE69B),
        (0xE790, 0xE790),
        (0xE807, 0xE807),
        (0xE80A, 0xE80B),
        (0xE816, 0xE816),
        (0xE81B, 0xE81D),
        (0xE820, 0xE820),
        (0xE845, 0xE850),
        (0xF000, 0xF002),
        (0xF004, 0xF005),
        (0xF007, 0xF00E),
        (0xF010, 0xF013),
        (0xF015, 0xF015),
        (0xF017, 0xF019),
        (0xF01C, 0xF01C),
        (0xF01E, 0xF01E),
        (0xF021, 0xF03E),
        (0xF041, 0xF044),
        (0xF047, 0xF04E),
        (0xF050, 0xF05B),
        (0xF05E, 0xF05E),
        (0xF060, 0xF066),
        (0xF068, 0xF068),
        (0xF06A, 0xF06E),
        (0xF070, 0xF07E),
        (0xF080, 0xF080),
        (0xF083, 0xF086),
        (0xF089, 0xF089),
        (0xF08B, 0xF08B),
        (0xF08D, 0xF08E),
        (0xF090, 0xF091),
        (0xF093, 0xF095),
        (0xF098, 0xF098),
        (0xF09C, 0xF09E),
        (0xF0A0, 0xF0A1),
        (0xF0A3, 0xF0AE),
        (0xF0B0, 0xF0B2),
        (0xF0C0, 0xF0CE),
        (0xF0D0, 0xF0D1),
        (0xF0D6, 0xF0DE),
        (0xF0E0, 0xF0E0),
        (0xF0E2, 0xF0E3),
        (0xF0E7, 0xF0EE),
        (0xF0F0, 0xF0F4),
        (0xF0F8, 0xF0FE),
        (0xF100, 0xF107),
        (0xF109, 0xF10B),
        (0xF10D, 0xF10E),
        (0xF110, 0xF111),
        (0xF118, 0xF11C),
        (0xF11E, 0xF11E),
        (0xF120, 0xF122),
        (0xF124, 0xF127),
        (0xF129, 0xF129),
        (0xF12B, 0xF12E),
        (0xF130, 0xF135),
        (0xF137, 0xF13A),
        (0xF13D, 0xF13E),
        (0xF140, 0xF146),
        (0xF148, 0xF14E),
        (0xF150, 0xF154),
        (0xF156, 0xF159),
        (0xF15B, 0xF15E),
        (0xF160, 0xF165),
        (0xF175, 0xF178),
        (0xF182, 0xF183),
        (0xF185, 0xF188),
        (0xF191, 0xF193),
        (0xF195, 0xF195),
        (0xF197, 0xF197),
        (0xF199, 0xF199),
        (0xF19C, 0xF19D),
        (0xF1AB, 0xF1AE),
        (0xF1B0, 0xF1B0),
        (0xF1B2, 0xF1B3),
        (0xF1B8, 0xF1BB),
        (0xF1C0, 0xF1C9),
        (0xF1CD, 0xF1CE),
        (0xF1D8, 0xF1D8),
        (0xF1DA, 0xF1DA),
        (0xF1DC, 0xF1DE),
        (0xF1E0, 0xF1E6),
        (0xF1EA, 0xF1EC),
        (0xF1F6, 0xF1F6),
        (0xF1F8, 0xF1F9),
        (0xF1FB, 0xF1FE),
        (0xF200, 0xF201),
        (0xF204, 0xF207),
        (0xF20A, 0xF20B),
        (0xF217, 0xF21E),
        (0xF221, 0xF22D),
        (0xF233, 0xF236),
        (0xF238, 0xF239),
        (0xF240, 0xF249),
        (0xF24D, 0xF24E),
        (0xF251, 0xF25D),
        (0xF26C, 0xF26C),
        (0xF271, 0xF277),
        (0xF279, 0xF27A),
        (0xF28B, 0xF28B),
        (0xF28D, 0xF28D),
        (0xF290, 0xF291),
        (0xF29A, 0xF29A),
        (0xF29D, 0xF29E),
        (0xF2A0, 0xF2A4),
        (0xF2A7, 0xF2A8),
        (0xF2B4, 0xF2B6),
        (0xF2B9, 0xF2B9),
        (0xF2BB, 0xF2BB),
        (0xF2BD, 0xF2BD),
        (0xF2C1, 0xF2C2),
        (0xF2C7, 0xF2CE),
        (0xF2D0, 0xF2D3),
        (0xF2DB, 0xF2DC),
        (0xF2E5, 0xF2E5),
        (0xF2E7, 0xF2E7),
        (0xF2EA, 0xF2EA),
        (0xF2ED, 0xF2ED),
        (0xF2F1, 0xF2F2),
        (0xF2F5, 0xF2F6),
        (0xF2F9, 0xF2F9),
        (0xF2FE, 0xF2FE),
        (0xF302, 0xF306),
        (0xF309, 0xF30C),
        (0xF312, 0xF312),
        (0xF31C, 0xF31C),
        (0xF31E, 0xF31E),
        (0xF328, 0xF328),
        (0xF337, 0xF338),
        (0xF34E, 0xF34E),
        (0xF358, 0xF35B),
        (0xF35D, 0xF35D),
        (0xF360, 0xF360),
        (0xF362, 0xF363),
        (0xF386, 0xF387),
        (0xF390, 0xF390),
        (0xF3A5, 0xF3A5),
        (0xF3BE, 0xF3BF),
        (0xF3C1, 0xF3C1),
        (0xF3C5, 0xF3C5),
        (0xF3C9, 0xF3C9),
        (0xF3CD, 0xF3CF),
        (0xF3D1, 0xF3D1),
        (0xF3DD, 0xF3DD),
        (0xF3E0, 0xF3E0),
        (0xF3E5, 0xF3E5),
        (0xF3ED, 0xF3ED),
        (0xF3FA, 0xF3FB),
        (0xF3FF, 0xF3FF),
        (0xF410, 0xF410),
        (0xF422, 0xF422),
        (0xF424, 0xF424),
        (0xF432, 0xF434),
        (0xF436, 0xF436),
        (0xF439, 0xF43A),
        (0xF43C, 0xF43C),
        (0xF43F, 0xF43F),
        (0xF441, 0xF441),
        (0xF443, 0xF443),
        (0xF445, 0xF445),
        (0xF447, 0xF447),
        (0xF44B, 0xF44B),
        (0xF44E, 0xF44E),
        (0xF450, 0xF450),
        (0xF453, 0xF453),
        (0xF458, 0xF458),
        (0xF45C, 0xF45D),
        (0xF45F, 0xF45F),
        (0xF461, 0xF462),
        (0xF466, 0xF466),
        (0xF468, 0xF46D),
        (0xF470, 0xF472),
        (0xF474, 0xF474),
        (0xF477, 0xF479),
        (0xF47E, 0xF47F),
        (0xF481, 0xF482),
        (0xF484, 0xF487),
        (0xF48B, 0xF48B),
        (0xF48D, 0xF48E),
        (0xF490, 0xF494),
        (0xF496, 0xF497),
        (0xF49E, 0xF49E),
        (0xF4AD, 0xF4AD),
        (0xF4B3, 0xF4B3),
        (0xF4B8, 0xF4BA),
        (0xF4BD, 0xF4BE),
        (0xF4C0, 0xF4C2),
        (0xF4C4, 0xF4C4),
        (0xF4CD, 0xF4CE),
        (0xF4D3, 0xF4D3),
        (0xF4D6, 0xF4DB),
        (0xF4DE, 0xF4DF),
        (0xF4E2, 0xF4E3),
        (0xF4FB, 0xF509),
        (0xF515, 0xF52B),
        (0xF52D, 0xF530),
        (0xF532, 0xF535),
        (0xF537, 0xF540),
        (0xF542, 0xF58E),
        (0xF590, 0xF591),
        (0xF593, 0xF59D),
        (0xF59F, 0xF5A2),
        (0xF5A4, 0xF5A7),
        (0xF5AA, 0xF5B1),
        (0xF5B3, 0xF5B4),
        (0xF5B6, 0xF5B8),
        (0xF5BA, 0xF5BD),
        (0xF5BF, 0xF5C5),
        (0xF5C7, 0xF5CA),
        (0xF5CD, 0xF5CE),
        (0xF5D0, 0xF5D2),
        (0xF5D7, 0xF5D7),
        (0xF5DA, 0xF5DA),
        (0xF5DC, 0xF5DC),
        (0xF5DE, 0xF5DF),
        (0xF5E1, 0xF5E1),
        (0xF5E4, 0xF5E4),
        (0xF5E7, 0xF5E7),
        (0xF5EB, 0xF5EB),
        (0xF5EE, 0xF5EE),
        (0xF5FC, 0xF5FD),
        (0xF601, 0xF601),
        (0xF604, 0xF604),
        (0xF610, 0xF610),
        (0xF613, 0xF613),
        (0xF619, 0xF619),
        (0xF61F, 0xF61F),
        (0xF621, 0xF621),
        (0xF624, 0xF625),
        (0xF629, 0xF62A),
        (0xF62E, 0xF630),
        (0xF637, 0xF637),
        (0xF63B, 0xF63C),
        (0xF641, 0xF641),
        (0xF644, 0xF644),
        (0xF647, 0xF647),
        (0xF64A, 0xF64A),
        (0xF64F, 0xF64F),
        (0xF651, 0xF651),
        (0xF653, 0xF655),
        (0xF658, 0xF658),
        (0xF65D, 0xF65E),
        (0xF662, 0xF662),
        (0xF664, 0xF666),
        (0xF669, 0xF66B),
        (0xF66D, 0xF66D),
        (0xF66F, 0xF66F),
        (0xF674, 0xF674),
        (0xF676, 0xF676),
        (0xF678, 0xF679),
        (0xF67B, 0xF67C),
        (0xF67F, 0xF67F),
        (0xF681, 0xF684),
        (0xF687, 0xF689),
        (0xF696, 0xF696),
        (0xF698, 0xF69B),
        (0xF6A0, 0xF6A1),
        (0xF6A7, 0xF6A9),
        (0xF6AD, 0xF6AD),
        (0xF6B6, 0xF6B7),
        (0xF6BB, 0xF6BB),
        (0xF6BE, 0xF6BE),
        (0xF6C0, 0xF6C0),
        (0xF6C3, 0xF6C4),
        (0xF6C8, 0xF6C8),
        (0xF6CF, 0xF6CF),
        (0xF6D1, 0xF6D1),
        (0xF6D3, 0xF6D3),
        (0xF6D5, 0xF6D5),
        (0xF6D7, 0xF6D7),
        (0xF6D9, 0xF6D9),
        (0xF6DD, 0xF6DE),
        (0xF6E2, 0xF6E3),
        (0xF6E6, 0xF6E6),
        (0xF6E8, 0xF6E8),
        (0xF6EC, 0xF6ED),
        (0xF6F0, 0xF6F2),
        (0xF6FA, 0xF6FA),
        (0xF6FC, 0xF6FC),
        (0xF6FF, 0xF700),
        (0xF70B, 0xF70C),
        (0xF70E, 0xF70E),
        (0xF714, 0xF715),
        (0xF717, 0xF717),
        (0xF71E, 0xF71E),
        (0xF722, 0xF722),
        (0xF728, 0xF729),
        (0xF72B, 0xF72B),
        (0xF72E, 0xF72F),
        (0xF73B, 0xF73D),
        (0xF740, 0xF740),
        (0xF743, 0xF743),
        (0xF747, 0xF747),
        (0xF74D, 0xF74D),
        (0xF751, 0xF753),
        (0xF756, 0xF756),
        (0xF75A, 0xF75B),
        (0xF75E, 0xF75F),
        (0xF769, 0xF769),
        (0xF76B, 0xF76C),
        (0xF76F, 0xF770),
        (0xF772, 0xF773),
        (0xF77C, 0xF77D),
        (0xF780, 0xF781),
        (0xF783, 0xF784),
        (0xF786, 0xF788),
        (0xF78C, 0xF78C),
        (0xF793, 0xF794),
        (0xF796, 0xF796),
        (0xF79C, 0xF79C),
        (0xF79F, 0xF7A0),
        (0xF7A2, 0xF7A2),
        (0xF7A4, 0xF7A6),
        (0xF7A9, 0xF7AB),
        (0xF7AD, 0xF7AE),
        (0xF7B5, 0xF7B6),
        (0xF7B9, 0xF7BA),
        (0xF7BD, 0xF7BD),
        (0xF7BF, 0xF7C0),
        (0xF7C2, 0xF7C2),
        (0xF7C4, 0xF7C5),
        (0xF7C9, 0xF7CA),
        (0xF7CC, 0xF7CE),
        (0xF7D0, 0xF7D0),
        (0xF7D2, 0xF7D2),
        (0xF7D7, 0xF7DA),
        (0xF7E4, 0xF7E6),
        (0xF7EC, 0xF7EC),
        (0xF7EF, 0xF7EF),
        (0xF7F2, 0xF7F3),
        (0xF7F5, 0xF7F5),
        (0xF7F7, 0xF7F7),
        (0xF7FA, 0xF7FB),
        (0xF802, 0xF802),
        (0xF805, 0xF807),
        (0xF80D, 0xF80D),
        (0xF80F, 0xF810),
        (0xF812, 0xF812),
        (0xF815, 0xF816),
        (0xF818, 0xF818),
        (0xF81D, 0xF81D),
        (0xF827, 0xF82A),
        (0xF82F, 0xF82F),
        (0xF83E, 0xF83E),
        (0xF84A, 0xF84A),
        (0xF84C, 0xF84C),
        (0xF850, 0xF850),
        (0xF853, 0xF853),
        (0xF85E, 0xF85E),
        (0xF863, 0xF863),
        (0xF86D, 0xF86D),
        (0xF879, 0xF879),
        (0xF87B, 0xF87D),
        (0xF881, 0xF882),
        (0xF884, 0xF887),
        (0xF891, 0xF891),
        (0xF897, 0xF897),
        (0xF8C0, 0xF8C1),
        (0xF8CC, 0xF8CC),
        (0xF8D7, 0xF8D7),
        (0xF8D9, 0xF8D9),
        (0xF8EF, 0xF8EF),
        (0xF8FF, 0xF8FF),
    ];

    pub const BRANDS_GLYPH_RANGES: &[(u16, u16)] = &[
        (0xE007, 0xE007),
        (0xE013, 0xE013),
        (0xE01A, 0xE01A),
        (0xE01E, 0xE01E),
        (0xE049, 0xE049),
        (0xE052, 0xE052),
        (0xE055, 0xE057),
        (0xE077, 0xE084),
        (0xE087, 0xE088),
        (0xE2D0, 0xE2D0),
        (0xE340, 0xE340),
        (0xE360, 0xE360),
        (0xE3D9, 0xE3D9),
        (0xE40F, 0xE40F),
        (0xE43A, 0xE43A),
        (0xE44A, 0xE44A),
        (0xE499, 0xE499),
        (0xE49B, 0xE49B),
        (0xE4A0, 0xE4A0),
        (0xE530, 0xE531),
        (0xE570, 0xE570),
        (0xE5AC, 0xE5AE),
        (0xE5C6, 0xE5C7),
        (0xE60B, 0xE60C),
        (0xE618, 0xE61B),
        (0xE62B, 0xE62B),
        (0xE62D, 0xE62F),
        (0xE63B, 0xE63D),
        (0xE640, 0xE641),
        (0xE65C, 0xE65C),
        (0xE663, 0xE663),
        (0xE671, 0xE671),
        (0xE67B, 0xE67C),
        (0xE682, 0xE684),
        (0xE693, 0xE694),
        (0xE69F, 0xE69F),
        (0xE6A2, 0xE6A3),
        (0xE7CF, 0xE7D0),
        (0xE7D4, 0xE7DE),
        (0xE7E2, 0xE7E4),
        (0xE7FF, 0xE7FF),
        (0xE812, 0xE812),
        (0xE833, 0xE833),
        (0xE838, 0xE838),
        (0xE840, 0xE840),
        (0xE844, 0xE844),
        (0xE851, 0xE861),
        (0xE863, 0xE86B),
        (0xE86D, 0xE86F),
        (0xE879, 0xE879),
        (0xE87B, 0xE87B),
        (0xE88A, 0xE88A),
        (0xE8AB, 0xE8AB),
        (0xF081, 0xF082),
        (0xF08C, 0xF08C),
        (0xF092, 0xF092),
        (0xF099, 0xF09B),
        (0xF0D2, 0xF0D5),
        (0xF0E1, 0xF0E1),
        (0xF113, 0xF113),
        (0xF136, 0xF136),
        (0xF13B, 0xF13C),
        (0xF15A, 0xF15A),
        (0xF167, 0xF169),
        (0xF16B, 0xF16E),
        (0xF170, 0xF171),
        (0xF173, 0xF174),
        (0xF179, 0xF17E),
        (0xF180, 0xF181),
        (0xF184, 0xF184),
        (0xF189, 0xF18D),
        (0xF194, 0xF194),
        (0xF198, 0xF198),
        (0xF19A, 0xF19B),
        (0xF19E, 0xF19E),
        (0xF1A0, 0xF1AA),
        (0xF1B4, 0xF1B7),
        (0xF1BC, 0xF1BE),
        (0xF1CA, 0xF1CC),
        (0xF1D0, 0xF1D7),
        (0xF1E7, 0xF1E9),
        (0xF1ED, 0xF1EE),
        (0xF1F0, 0xF1F5),
        (0xF202, 0xF203),
        (0xF208, 0xF209),
        (0xF20D, 0xF20E),
        (0xF210, 0xF216),
        (0xF231, 0xF232),
        (0xF237, 0xF237),
        (0xF23A, 0xF23E),
        (0xF24B, 0xF24C),
        (0xF25E, 0xF25E),
        (0xF260, 0xF261),
        (0xF263, 0xF26B),
        (0xF26D, 0xF26E),
        (0xF270, 0xF270),
        (0xF27C, 0xF27E),
        (0xF280, 0xF282),
        (0xF284, 0xF28A),
        (0xF293, 0xF294),
        (0xF296, 0xF299),
        (0xF2A5, 0xF2A6),
        (0xF2A9, 0xF2AB),
        (0xF2AD, 0xF2AE),
        (0xF2B0, 0xF2B4),
        (0xF2B8, 0xF2B8),
        (0xF2C4, 0xF2C6),
        (0xF2D5, 0xF2DA),
        (0xF2DD, 0xF2DE),
        (0xF2E0, 0xF2E0),
        (0xF35C, 0xF35C),
        (0xF368, 0xF375),
        (0xF378, 0xF37D),
        (0xF37F, 0xF380),
        (0xF383, 0xF385),
        (0xF388, 0xF388),
        (0xF38B, 0xF38F),
        (0xF391, 0xF397),
        (0xF399, 0xF39A),
        (0xF39D, 0xF39F),
        (0xF3A1, 0xF3A4),
        (0xF3A6, 0xF3B2),
        (0xF3B4, 0xF3BD),
        (0xF3C0, 0xF3C0),
        (0xF3C3, 0xF3C4),
        (0xF3C6, 0xF3C6),
        (0xF3C8, 0xF3C8),
        (0xF3CA, 0xF3CC),
        (0xF3D0, 0xF3D0),
        (0xF3D2, 0xF3DC),
        (0xF3DF, 0xF3DF),
        (0xF3E1, 0xF3E4),
        (0xF3E6, 0xF3EC),
        (0xF3EE, 0xF3EE),
        (0xF3F3, 0xF3F3),
        (0xF3F5, 0xF3F9),
        (0xF402, 0xF405),
        (0xF407, 0xF40D),
        (0xF411, 0xF417),
        (0xF419, 0xF421),
        (0xF423, 0xF423),
        (0xF426, 0xF431),
        (0xF44D, 0xF44D),
        (0xF452, 0xF452),
        (0xF457, 0xF457),
        (0xF459, 0xF459),
        (0xF4D5, 0xF4D5),
        (0xF4E4, 0xF4E5),
        (0xF4E7, 0xF4F9),
        (0xF50A, 0xF514),
        (0xF592, 0xF592),
        (0xF59E, 0xF59E),
        (0xF5A3, 0xF5A3),
        (0xF5A8, 0xF5A8),
        (0xF5B2, 0xF5B2),
        (0xF5B5, 0xF5B5),
        (0xF5BE, 0xF5BE),
        (0xF5C6, 0xF5C6),
        (0xF5CC, 0xF5CC),
        (0xF5CF, 0xF5CF),
        (0xF5F1, 0xF5F1),
        (0xF5F7, 0xF5F7),
        (0xF5FA, 0xF5FA),
        (0xF60F, 0xF60F),
        (0xF612, 0xF612),
        (0xF63F, 0xF63F),
        (0xF642, 0xF642),
        (0xF69D, 0xF69D),
        (0xF6C9, 0xF6CA),
        (0xF6CC, 0xF6CC),
        (0xF6DC, 0xF6DC),
        (0xF730, 0xF731),
        (0xF75D, 0xF75D),
        (0xF77A, 0xF77B),
        (0xF785, 0xF785),
        (0xF789, 0xF789),
        (0xF78D, 0xF78D),
        (0xF790, 0xF791),
        (0xF797, 0xF799),
        (0xF7AF, 0xF7B1),
        (0xF7B3, 0xF7B3),
        (0xF7BB, 0xF7BC),
        (0xF7C6, 0xF7C6),
        (0xF7D3, 0xF7D3),
        (0xF7D6, 0xF7D6),
        (0xF7DF, 0xF7E1),
        (0xF7E3, 0xF7E3),
        (0xF834, 0xF83D),
        (0xF83F, 0xF842),
        (0xF89E, 0xF89E),
        (0xF8A6, 0xF8A6),
        (0xF8CA, 0xF8CA),
        (0xF8D2, 0xF8D2),
        (0xF8E1, 0xF8E1),
        (0xF8E8, 0xF8E8),
    ];

    pub const ICON_FA7_EXCLAMATION: char = '\u{21}';
    pub const ICON_FA7_HASHTAG: char = '\u{23}';
    pub const ICON_FA7_DOLLAR_SIGN: char = '\u{24}';
    pub const ICON_FA7_PERCENT: char = '\u{25}';
    pub const ICON_FA7_ASTERISK: char = '\u{2A}';
    pub const ICON_FA7_PLUS: char = '\u{2B}';
    pub const ICON_FA7_0: char = '\u{30}';
    pub const ICON_FA7_1: char = '\u{31}';
    pub const ICON_FA7_2: char = '\u{32}';
    pub const ICON_FA7_3: char = '\u{33}';
    pub const ICON_FA7_4: char = '\u{34}';
    pub const ICON_FA7_5: char = '\u{35}';
    pub const ICON_FA7_6: char = '\u{36}';
    pub const ICON_FA7_7: char = '\u{37}';
    pub const ICON_FA7_8: char = '\u{38}';
    pub const ICON_FA7_9: char = '\u{39}';
    pub const ICON_FA7_LESS_THAN: char = '\u{3C}';
    pub const ICON_FA7_EQUALS: char = '\u{3D}';
    pub const ICON_FA7_GREATER_THAN: char = '\u{3E}';
    pub const ICON_FA7_QUESTION: char = '\u{3F}';
    pub const ICON_FA7_AT: char = '\u{40}';
    pub const ICON_FA7_A: char = '\u{41}';
    pub const ICON_FA7_B: char = '\u{42}';
    pub const ICON_FA7_C: char = '\u{43}';
    pub const ICON_FA7_D: char = '\u{44}';
    pub const ICON_FA7_E: char = '\u{45}';
    pub const ICON_FA7_F: char = '\u{46}';
    pub const ICON_FA7_G: char = '\u{47}';
    pub const ICON_FA7_H: char = '\u{48}';
    pub const ICON_FA7_I: char = '\u{49}';
    pub const ICON_FA7_J: char = '\u{4A}';
    pub const ICON_FA7_K: char = '\u{4B}';
    pub const ICON_FA7_L: char = '\u{4C}';
    pub const ICON_FA7_M: char = '\u{4D}';
    pub const ICON_FA7_N: char = '\u{4E}';
    pub const ICON_FA7_O: char = '\u{4F}';
    pub const ICON_FA7_P: char = '\u{50}';
    pub const ICON_FA7_Q: char = '\u{51}';
    pub const ICON_FA7_R: char = '\u{52}';
    pub const ICON_FA7_S: char = '\u{53}';
    pub const ICON_FA7_T: char = '\u{54}';
    pub const ICON_FA7_U: char = '\u{55}';
    pub const ICON_FA7_V: char = '\u{56}';
    pub const ICON_FA7_W: char = '\u{57}';
    pub const ICON_FA7_X: char = '\u{58}';
    pub const ICON_FA7_Y: char = '\u{59}';
    pub const ICON_FA7_Z: char = '\u{5A}';
    pub const ICON_FA7_FAUCET: char = '\u{E005}';
    pub const ICON_FA7_FAUCET_DRIP: char = '\u{E006}';
    pub const ICON_FA7_HOUSE_CHIMNEY_WINDOW: char = '\u{E00D}';
    pub const ICON_FA7_HOUSE_SIGNAL: char = '\u{E012}';
    pub const ICON_FA7_TEMPERATURE_ARROW_DOWN: char = '\u{E03F}';
    pub const ICON_FA7_TEMPERATURE_ARROW_UP: char = '\u{E040}';
    pub const ICON_FA7_TRAILER: char = '\u{E041}';
    pub const ICON_FA7_BACTERIA: char = '\u{E059}';
    pub const ICON_FA7_BACTERIUM: char = '\u{E05A}';
    pub const ICON_FA7_BOX_TISSUE: char = '\u{E05B}';
    pub const ICON_FA7_HAND_HOLDING_MEDICAL: char = '\u{E05C}';
    pub const ICON_FA7_HAND_SPARKLES: char = '\u{E05D}';
    pub const ICON_FA7_HANDS_BUBBLES: char = '\u{E05E}';
    pub const ICON_FA7_HANDSHAKE_SLASH: char = '\u{E060}';
    pub const ICON_FA7_HEAD_SIDE_COUGH: char = '\u{E061}';
    pub const ICON_FA7_HEAD_SIDE_COUGH_SLASH: char = '\u{E062}';
    pub const ICON_FA7_HEAD_SIDE_MASK: char = '\u{E063}';
    pub const ICON_FA7_HEAD_SIDE_VIRUS: char = '\u{E064}';
    pub const ICON_FA7_HOUSE_CHIMNEY_USER: char = '\u{E065}';
    pub const ICON_FA7_HOUSE_LAPTOP: char = '\u{E066}';
    pub const ICON_FA7_LUNGS_VIRUS: char = '\u{E067}';
    pub const ICON_FA7_PEOPLE_ARROWS: char = '\u{E068}';
    pub const ICON_FA7_PLANE_SLASH: char = '\u{E069}';
    pub const ICON_FA7_PUMP_MEDICAL: char = '\u{E06A}';
    pub const ICON_FA7_PUMP_SOAP: char = '\u{E06B}';
    pub const ICON_FA7_SHIELD_VIRUS: char = '\u{E06C}';
    pub const ICON_FA7_SINK: char = '\u{E06D}';
    pub const ICON_FA7_SOAP: char = '\u{E06E}';
    pub const ICON_FA7_STOPWATCH_20: char = '\u{E06F}';
    pub const ICON_FA7_SHOP_SLASH: char = '\u{E070}';
    pub const ICON_FA7_STORE_SLASH: char = '\u{E071}';
    pub const ICON_FA7_TOILET_PAPER_SLASH: char = '\u{E072}';
    pub const ICON_FA7_USERS_SLASH: char = '\u{E073}';
    pub const ICON_FA7_VIRUS: char = '\u{E074}';
    pub const ICON_FA7_VIRUS_SLASH: char = '\u{E075}';
    pub const ICON_FA7_VIRUSES: char = '\u{E076}';
    pub const ICON_FA7_VEST: char = '\u{E085}';
    pub const ICON_FA7_VEST_PATCHES: char = '\u{E086}';
    pub const ICON_FA7_ARROW_TREND_DOWN: char = '\u{E097}';
    pub const ICON_FA7_ARROW_TREND_UP: char = '\u{E098}';
    pub const ICON_FA7_ARROW_UP_FROM_BRACKET: char = '\u{E09A}';
    pub const ICON_FA7_AUSTRAL_SIGN: char = '\u{E0A9}';
    pub const ICON_FA7_BAHT_SIGN: char = '\u{E0AC}';
    pub const ICON_FA7_BITCOIN_SIGN: char = '\u{E0B4}';
    pub const ICON_FA7_BOLT_LIGHTNING: char = '\u{E0B7}';
    pub const ICON_FA7_BOOK_BOOKMARK: char = '\u{E0BB}';
    pub const ICON_FA7_CAMERA_ROTATE: char = '\u{E0D8}';
    pub const ICON_FA7_CEDI_SIGN: char = '\u{E0DF}';
    pub const ICON_FA7_CHART_COLUMN: char = '\u{E0E3}';
    pub const ICON_FA7_CHART_GANTT: char = '\u{E0E4}';
    pub const ICON_FA7_CLAPPERBOARD: char = '\u{E131}';
    pub const ICON_FA7_CLOSED_CAPTIONING_SLASH: char = '\u{E135}';
    pub const ICON_FA7_CLOVER: char = '\u{E139}';
    pub const ICON_FA7_CODE_COMPARE: char = '\u{E13A}';
    pub const ICON_FA7_CODE_FORK: char = '\u{E13B}';
    pub const ICON_FA7_CODE_PULL_REQUEST: char = '\u{E13C}';
    pub const ICON_FA7_COLON_SIGN: char = '\u{E140}';
    pub const ICON_FA7_CRUZEIRO_SIGN: char = '\u{E152}';
    pub const ICON_FA7_DISPLAY: char = '\u{E163}';
    pub const ICON_FA7_DONG_SIGN: char = '\u{E169}';
    pub const ICON_FA7_ELEVATOR: char = '\u{E16D}';
    pub const ICON_FA7_FILTER_CIRCLE_XMARK: char = '\u{E17B}';
    pub const ICON_FA7_FLORIN_SIGN: char = '\u{E184}';
    pub const ICON_FA7_FOLDER_CLOSED: char = '\u{E185}';
    pub const ICON_FA7_FRANC_SIGN: char = '\u{E18F}';
    pub const ICON_FA7_GUARANI_SIGN: char = '\u{E19A}';
    pub const ICON_FA7_GUN: char = '\u{E19B}';
    pub const ICON_FA7_HANDS_CLAPPING: char = '\u{E1A8}';
    pub const ICON_FA7_HOUSE_USER: char = '\u{E1B0}';
    pub const ICON_FA7_INDIAN_RUPEE_SIGN: char = '\u{E1BC}';
    pub const ICON_FA7_KIP_SIGN: char = '\u{E1C4}';
    pub const ICON_FA7_LARI_SIGN: char = '\u{E1C8}';
    pub const ICON_FA7_LITECOIN_SIGN: char = '\u{E1D3}';
    pub const ICON_FA7_MANAT_SIGN: char = '\u{E1D5}';
    pub const ICON_FA7_MASK_FACE: char = '\u{E1D7}';
    pub const ICON_FA7_MILL_SIGN: char = '\u{E1ED}';
    pub const ICON_FA7_MONEY_BILLS: char = '\u{E1F3}';
    pub const ICON_FA7_NAIRA_SIGN: char = '\u{E1F6}';
    pub const ICON_FA7_NOTDEF: char = '\u{E1FE}';
    pub const ICON_FA7_PANORAMA: char = '\u{E209}';
    pub const ICON_FA7_PESETA_SIGN: char = '\u{E221}';
    pub const ICON_FA7_PESO_SIGN: char = '\u{E222}';
    pub const ICON_FA7_PLANE_UP: char = '\u{E22D}';
    pub const ICON_FA7_RUPIAH_SIGN: char = '\u{E23D}';
    pub const ICON_FA7_STAIRS: char = '\u{E289}';
    pub const ICON_FA7_TIMELINE: char = '\u{E29C}';
    pub const ICON_FA7_TRUCK_FRONT: char = '\u{E2B7}';
    pub const ICON_FA7_TURKISH_LIRA_SIGN: char = '\u{E2BB}';
    pub const ICON_FA7_VAULT: char = '\u{E2C5}';
    pub const ICON_FA7_WAND_MAGIC_SPARKLES: char = '\u{E2CA}';
    pub const ICON_FA7_WHEAT_AWN: char = '\u{E2CD}';
    pub const ICON_FA7_WHEELCHAIR_MOVE: char = '\u{E2CE}';
    pub const ICON_FA7_BANGLADESHI_TAKA_SIGN: char = '\u{E2E6}';
    pub const ICON_FA7_BOWL_RICE: char = '\u{E2EB}';
    pub const ICON_FA7_PERSON_PREGNANT: char = '\u{E31E}';
    pub const ICON_FA7_HOUSE_CHIMNEY: char = '\u{E3AF}';
    pub const ICON_FA7_HOUSE_CRACK: char = '\u{E3B1}';
    pub const ICON_FA7_HOUSE_MEDICAL: char = '\u{E3B2}';
    pub const ICON_FA7_CENT_SIGN: char = '\u{E3F5}';
    pub const ICON_FA7_PLUS_MINUS: char = '\u{E43C}';
    pub const ICON_FA7_SAILBOAT: char = '\u{E445}';
    pub const ICON_FA7_SECTION: char = '\u{E447}';
    pub const ICON_FA7_SHRIMP: char = '\u{E448}';
    pub const ICON_FA7_BRAZILIAN_REAL_SIGN: char = '\u{E46C}';
    pub const ICON_FA7_CHART_SIMPLE: char = '\u{E473}';
    pub const ICON_FA7_DIAGRAM_NEXT: char = '\u{E476}';
    pub const ICON_FA7_DIAGRAM_PREDECESSOR: char = '\u{E477}';
    pub const ICON_FA7_DIAGRAM_SUCCESSOR: char = '\u{E47A}';
    pub const ICON_FA7_EARTH_OCEANIA: char = '\u{E47B}';
    pub const ICON_FA7_BUG_SLASH: char = '\u{E490}';
    pub const ICON_FA7_FILE_CIRCLE_PLUS: char = '\u{E494}';
    pub const ICON_FA7_SHOP_LOCK: char = '\u{E4A5}';
    pub const ICON_FA7_VIRUS_COVID: char = '\u{E4A8}';
    pub const ICON_FA7_VIRUS_COVID_SLASH: char = '\u{E4A9}';
    pub const ICON_FA7_ANCHOR_CIRCLE_CHECK: char = '\u{E4AA}';
    pub const ICON_FA7_ANCHOR_CIRCLE_EXCLAMATION: char = '\u{E4AB}';
    pub const ICON_FA7_ANCHOR_CIRCLE_XMARK: char = '\u{E4AC}';
    pub const ICON_FA7_ANCHOR_LOCK: char = '\u{E4AD}';
    pub const ICON_FA7_ARROW_DOWN_UP_ACROSS_LINE: char = '\u{E4AF}';
    pub const ICON_FA7_ARROW_DOWN_UP_LOCK: char = '\u{E4B0}';
    pub const ICON_FA7_ARROW_RIGHT_TO_CITY: char = '\u{E4B3}';
    pub const ICON_FA7_ARROW_UP_FROM_GROUND_WATER: char = '\u{E4B5}';
    pub const ICON_FA7_ARROW_UP_FROM_WATER_PUMP: char = '\u{E4B6}';
    pub const ICON_FA7_ARROW_UP_RIGHT_DOTS: char = '\u{E4B7}';
    pub const ICON_FA7_ARROWS_DOWN_TO_LINE: char = '\u{E4B8}';
    pub const ICON_FA7_ARROWS_DOWN_TO_PEOPLE: char = '\u{E4B9}';
    pub const ICON_FA7_ARROWS_LEFT_RIGHT_TO_LINE: char = '\u{E4BA}';
    pub const ICON_FA7_ARROWS_SPIN: char = '\u{E4BB}';
    pub const ICON_FA7_ARROWS_SPLIT_UP_AND_LEFT: char = '\u{E4BC}';
    pub const ICON_FA7_ARROWS_TO_CIRCLE: char = '\u{E4BD}';
    pub const ICON_FA7_ARROWS_TO_DOT: char = '\u{E4BE}';
    pub const ICON_FA7_ARROWS_TO_EYE: char = '\u{E4BF}';
    pub const ICON_FA7_ARROWS_TURN_RIGHT: char = '\u{E4C0}';
    pub const ICON_FA7_ARROWS_TURN_TO_DOTS: char = '\u{E4C1}';
    pub const ICON_FA7_ARROWS_UP_TO_LINE: char = '\u{E4C2}';
    pub const ICON_FA7_BORE_HOLE: char = '\u{E4C3}';
    pub const ICON_FA7_BOTTLE_DROPLET: char = '\u{E4C4}';
    pub const ICON_FA7_BOTTLE_WATER: char = '\u{E4C5}';
    pub const ICON_FA7_BOWL_FOOD: char = '\u{E4C6}';
    pub const ICON_FA7_BOXES_PACKING: char = '\u{E4C7}';
    pub const ICON_FA7_BRIDGE: char = '\u{E4C8}';
    pub const ICON_FA7_BRIDGE_CIRCLE_CHECK: char = '\u{E4C9}';
    pub const ICON_FA7_BRIDGE_CIRCLE_EXCLAMATION: char = '\u{E4CA}';
    pub const ICON_FA7_BRIDGE_CIRCLE_XMARK: char = '\u{E4CB}';
    pub const ICON_FA7_BRIDGE_LOCK: char = '\u{E4CC}';
    pub const ICON_FA7_BRIDGE_WATER: char = '\u{E4CE}';
    pub const ICON_FA7_BUCKET: char = '\u{E4CF}';
    pub const ICON_FA7_BUGS: char = '\u{E4D0}';
    pub const ICON_FA7_BUILDING_CIRCLE_ARROW_RIGHT: char = '\u{E4D1}';
    pub const ICON_FA7_BUILDING_CIRCLE_CHECK: char = '\u{E4D2}';
    pub const ICON_FA7_BUILDING_CIRCLE_EXCLAMATION: char = '\u{E4D3}';
    pub const ICON_FA7_BUILDING_CIRCLE_XMARK: char = '\u{E4D4}';
    pub const ICON_FA7_BUILDING_FLAG: char = '\u{E4D5}';
    pub const ICON_FA7_BUILDING_LOCK: char = '\u{E4D6}';
    pub const ICON_FA7_BUILDING_NGO: char = '\u{E4D7}';
    pub const ICON_FA7_BUILDING_SHIELD: char = '\u{E4D8}';
    pub const ICON_FA7_BUILDING_UN: char = '\u{E4D9}';
    pub const ICON_FA7_BUILDING_USER: char = '\u{E4DA}';
    pub const ICON_FA7_BUILDING_WHEAT: char = '\u{E4DB}';
    pub const ICON_FA7_BURST: char = '\u{E4DC}';
    pub const ICON_FA7_CAR_ON: char = '\u{E4DD}';
    pub const ICON_FA7_CAR_TUNNEL: char = '\u{E4DE}';
    pub const ICON_FA7_CHILD_COMBATANT: char = '\u{E4E0}';
    pub const ICON_FA7_CHILDREN: char = '\u{E4E1}';
    pub const ICON_FA7_CIRCLE_NODES: char = '\u{E4E2}';
    pub const ICON_FA7_CLIPBOARD_QUESTION: char = '\u{E4E3}';
    pub const ICON_FA7_CLOUD_SHOWERS_WATER: char = '\u{E4E4}';
    pub const ICON_FA7_COMPUTER: char = '\u{E4E5}';
    pub const ICON_FA7_CUBES_STACKED: char = '\u{E4E6}';
    pub const ICON_FA7_ENVELOPE_CIRCLE_CHECK: char = '\u{E4E8}';
    pub const ICON_FA7_EXPLOSION: char = '\u{E4E9}';
    pub const ICON_FA7_FERRY: char = '\u{E4EA}';
    pub const ICON_FA7_FILE_CIRCLE_EXCLAMATION: char = '\u{E4EB}';
    pub const ICON_FA7_FILE_CIRCLE_MINUS: char = '\u{E4ED}';
    pub const ICON_FA7_FILE_CIRCLE_QUESTION: char = '\u{E4EF}';
    pub const ICON_FA7_FILE_SHIELD: char = '\u{E4F0}';
    pub const ICON_FA7_FIRE_BURNER: char = '\u{E4F1}';
    pub const ICON_FA7_FISH_FINS: char = '\u{E4F2}';
    pub const ICON_FA7_FLASK_VIAL: char = '\u{E4F3}';
    pub const ICON_FA7_GLASS_WATER: char = '\u{E4F4}';
    pub const ICON_FA7_GLASS_WATER_DROPLET: char = '\u{E4F5}';
    pub const ICON_FA7_GROUP_ARROWS_ROTATE: char = '\u{E4F6}';
    pub const ICON_FA7_HAND_HOLDING_HAND: char = '\u{E4F7}';
    pub const ICON_FA7_HANDCUFFS: char = '\u{E4F8}';
    pub const ICON_FA7_HANDS_BOUND: char = '\u{E4F9}';
    pub const ICON_FA7_HANDS_HOLDING_CHILD: char = '\u{E4FA}';
    pub const ICON_FA7_HANDS_HOLDING_CIRCLE: char = '\u{E4FB}';
    pub const ICON_FA7_HEART_CIRCLE_BOLT: char = '\u{E4FC}';
    pub const ICON_FA7_HEART_CIRCLE_CHECK: char = '\u{E4FD}';
    pub const ICON_FA7_HEART_CIRCLE_EXCLAMATION: char = '\u{E4FE}';
    pub const ICON_FA7_HEART_CIRCLE_MINUS: char = '\u{E4FF}';
    pub const ICON_FA7_HEART_CIRCLE_PLUS: char = '\u{E500}';
    pub const ICON_FA7_HEART_CIRCLE_XMARK: char = '\u{E501}';
    pub const ICON_FA7_HELICOPTER_SYMBOL: char = '\u{E502}';
    pub const ICON_FA7_HELMET_UN: char = '\u{E503}';
    pub const ICON_FA7_HILL_AVALANCHE: char = '\u{E507}';
    pub const ICON_FA7_HILL_ROCKSLIDE: char = '\u{E508}';
    pub const ICON_FA7_HOUSE_CIRCLE_CHECK: char = '\u{E509}';
    pub const ICON_FA7_HOUSE_CIRCLE_EXCLAMATION: char = '\u{E50A}';
    pub const ICON_FA7_HOUSE_CIRCLE_XMARK: char = '\u{E50B}';
    pub const ICON_FA7_HOUSE_FIRE: char = '\u{E50C}';
    pub const ICON_FA7_HOUSE_FLAG: char = '\u{E50D}';
    pub const ICON_FA7_HOUSE_FLOOD_WATER: char = '\u{E50E}';
    pub const ICON_FA7_HOUSE_FLOOD_WATER_CIRCLE_ARROW_RIGHT: char = '\u{E50F}';
    pub const ICON_FA7_HOUSE_LOCK: char = '\u{E510}';
    pub const ICON_FA7_HOUSE_MEDICAL_CIRCLE_CHECK: char = '\u{E511}';
    pub const ICON_FA7_HOUSE_MEDICAL_CIRCLE_EXCLAMATION: char = '\u{E512}';
    pub const ICON_FA7_HOUSE_MEDICAL_CIRCLE_XMARK: char = '\u{E513}';
    pub const ICON_FA7_HOUSE_MEDICAL_FLAG: char = '\u{E514}';
    pub const ICON_FA7_HOUSE_TSUNAMI: char = '\u{E515}';
    pub const ICON_FA7_JAR: char = '\u{E516}';
    pub const ICON_FA7_JAR_WHEAT: char = '\u{E517}';
    pub const ICON_FA7_JET_FIGHTER_UP: char = '\u{E518}';
    pub const ICON_FA7_JUG_DETERGENT: char = '\u{E519}';
    pub const ICON_FA7_KITCHEN_SET: char = '\u{E51A}';
    pub const ICON_FA7_LAND_MINE_ON: char = '\u{E51B}';
    pub const ICON_FA7_LANDMARK_FLAG: char = '\u{E51C}';
    pub const ICON_FA7_LAPTOP_FILE: char = '\u{E51D}';
    pub const ICON_FA7_LINES_LEANING: char = '\u{E51E}';
    pub const ICON_FA7_LOCATION_PIN_LOCK: char = '\u{E51F}';
    pub const ICON_FA7_LOCUST: char = '\u{E520}';
    pub const ICON_FA7_MAGNIFYING_GLASS_ARROW_RIGHT: char = '\u{E521}';
    pub const ICON_FA7_MAGNIFYING_GLASS_CHART: char = '\u{E522}';
    pub const ICON_FA7_MARS_AND_VENUS_BURST: char = '\u{E523}';
    pub const ICON_FA7_MASK_VENTILATOR: char = '\u{E524}';
    pub const ICON_FA7_MATTRESS_PILLOW: char = '\u{E525}';
    pub const ICON_FA7_MOBILE_RETRO: char = '\u{E527}';
    pub const ICON_FA7_MONEY_BILL_TRANSFER: char = '\u{E528}';
    pub const ICON_FA7_MONEY_BILL_TREND_UP: char = '\u{E529}';
    pub const ICON_FA7_MONEY_BILL_WHEAT: char = '\u{E52A}';
    pub const ICON_FA7_MOSQUITO: char = '\u{E52B}';
    pub const ICON_FA7_MOSQUITO_NET: char = '\u{E52C}';
    pub const ICON_FA7_MOUND: char = '\u{E52D}';
    pub const ICON_FA7_MOUNTAIN_CITY: char = '\u{E52E}';
    pub const ICON_FA7_MOUNTAIN_SUN: char = '\u{E52F}';
    pub const ICON_FA7_OIL_WELL: char = '\u{E532}';
    pub const ICON_FA7_PEOPLE_GROUP: char = '\u{E533}';
    pub const ICON_FA7_PEOPLE_LINE: char = '\u{E534}';
    pub const ICON_FA7_PEOPLE_PULLING: char = '\u{E535}';
    pub const ICON_FA7_PEOPLE_ROBBERY: char = '\u{E536}';
    pub const ICON_FA7_PEOPLE_ROOF: char = '\u{E537}';
    pub const ICON_FA7_PERSON_ARROW_DOWN_TO_LINE: char = '\u{E538}';
    pub const ICON_FA7_PERSON_ARROW_UP_FROM_LINE: char = '\u{E539}';
    pub const ICON_FA7_PERSON_BREASTFEEDING: char = '\u{E53A}';
    pub const ICON_FA7_PERSON_BURST: char = '\u{E53B}';
    pub const ICON_FA7_PERSON_CANE: char = '\u{E53C}';
    pub const ICON_FA7_PERSON_CHALKBOARD: char = '\u{E53D}';
    pub const ICON_FA7_PERSON_CIRCLE_CHECK: char = '\u{E53E}';
    pub const ICON_FA7_PERSON_CIRCLE_EXCLAMATION: char = '\u{E53F}';
    pub const ICON_FA7_PERSON_CIRCLE_MINUS: char = '\u{E540}';
    pub const ICON_FA7_PERSON_CIRCLE_PLUS: char = '\u{E541}';
    pub const ICON_FA7_PERSON_CIRCLE_QUESTION: char = '\u{E542}';
    pub const ICON_FA7_PERSON_CIRCLE_XMARK: char = '\u{E543}';
    pub const ICON_FA7_PERSON_DRESS_BURST: char = '\u{E544}';
    pub const ICON_FA7_PERSON_DROWNING: char = '\u{E545}';
    pub const ICON_FA7_PERSON_FALLING: char = '\u{E546}';
    pub const ICON_FA7_PERSON_FALLING_BURST: char = '\u{E547}';
    pub const ICON_FA7_PERSON_HALF_DRESS: char = '\u{E548}';
    pub const ICON_FA7_PERSON_HARASSING: char = '\u{E549}';
    pub const ICON_FA7_PERSON_MILITARY_POINTING: char = '\u{E54A}';
    pub const ICON_FA7_PERSON_MILITARY_RIFLE: char = '\u{E54B}';
    pub const ICON_FA7_PERSON_MILITARY_TO_PERSON: char = '\u{E54C}';
    pub const ICON_FA7_PERSON_RAYS: char = '\u{E54D}';
    pub const ICON_FA7_PERSON_RIFLE: char = '\u{E54E}';
    pub const ICON_FA7_PERSON_SHELTER: char = '\u{E54F}';
    pub const ICON_FA7_PERSON_WALKING_ARROW_LOOP_LEFT: char = '\u{E551}';
    pub const ICON_FA7_PERSON_WALKING_ARROW_RIGHT: char = '\u{E552}';
    pub const ICON_FA7_PERSON_WALKING_DASHED_LINE_ARROW_RIGHT: char = '\u{E553}';
    pub const ICON_FA7_PERSON_WALKING_LUGGAGE: char = '\u{E554}';
    pub const ICON_FA7_PLANE_CIRCLE_CHECK: char = '\u{E555}';
    pub const ICON_FA7_PLANE_CIRCLE_EXCLAMATION: char = '\u{E556}';
    pub const ICON_FA7_PLANE_CIRCLE_XMARK: char = '\u{E557}';
    pub const ICON_FA7_PLANE_LOCK: char = '\u{E558}';
    pub const ICON_FA7_PLATE_WHEAT: char = '\u{E55A}';
    pub const ICON_FA7_PLUG_CIRCLE_BOLT: char = '\u{E55B}';
    pub const ICON_FA7_PLUG_CIRCLE_CHECK: char = '\u{E55C}';
    pub const ICON_FA7_PLUG_CIRCLE_EXCLAMATION: char = '\u{E55D}';
    pub const ICON_FA7_PLUG_CIRCLE_MINUS: char = '\u{E55E}';
    pub const ICON_FA7_PLUG_CIRCLE_PLUS: char = '\u{E55F}';
    pub const ICON_FA7_PLUG_CIRCLE_XMARK: char = '\u{E560}';
    pub const ICON_FA7_RANKING_STAR: char = '\u{E561}';
    pub const ICON_FA7_ROAD_BARRIER: char = '\u{E562}';
    pub const ICON_FA7_ROAD_BRIDGE: char = '\u{E563}';
    pub const ICON_FA7_ROAD_CIRCLE_CHECK: char = '\u{E564}';
    pub const ICON_FA7_ROAD_CIRCLE_EXCLAMATION: char = '\u{E565}';
    pub const ICON_FA7_ROAD_CIRCLE_XMARK: char = '\u{E566}';
    pub const ICON_FA7_ROAD_LOCK: char = '\u{E567}';
    pub const ICON_FA7_ROAD_SPIKES: char = '\u{E568}';
    pub const ICON_FA7_RUG: char = '\u{E569}';
    pub const ICON_FA7_SACK_XMARK: char = '\u{E56A}';
    pub const ICON_FA7_SCHOOL_CIRCLE_CHECK: char = '\u{E56B}';
    pub const ICON_FA7_SCHOOL_CIRCLE_EXCLAMATION: char = '\u{E56C}';
    pub const ICON_FA7_SCHOOL_CIRCLE_XMARK: char = '\u{E56D}';
    pub const ICON_FA7_SCHOOL_FLAG: char = '\u{E56E}';
    pub const ICON_FA7_SCHOOL_LOCK: char = '\u{E56F}';
    pub const ICON_FA7_SHEET_PLASTIC: char = '\u{E571}';
    pub const ICON_FA7_SHIELD_CAT: char = '\u{E572}';
    pub const ICON_FA7_SHIELD_DOG: char = '\u{E573}';
    pub const ICON_FA7_SHIELD_HEART: char = '\u{E574}';
    pub const ICON_FA7_SQUARE_NFI: char = '\u{E576}';
    pub const ICON_FA7_SQUARE_PERSON_CONFINED: char = '\u{E577}';
    pub const ICON_FA7_SQUARE_VIRUS: char = '\u{E578}';
    pub const ICON_FA7_STAFF_SNAKE: char = '\u{E579}';
    pub const ICON_FA7_SUN_PLANT_WILT: char = '\u{E57A}';
    pub const ICON_FA7_TARP: char = '\u{E57B}';
    pub const ICON_FA7_TARP_DROPLET: char = '\u{E57C}';
    pub const ICON_FA7_TENT: char = '\u{E57D}';
    pub const ICON_FA7_TENT_ARROW_DOWN_TO_LINE: char = '\u{E57E}';
    pub const ICON_FA7_TENT_ARROW_LEFT_RIGHT: char = '\u{E57F}';
    pub const ICON_FA7_TENT_ARROW_TURN_LEFT: char = '\u{E580}';
    pub const ICON_FA7_TENT_ARROWS_DOWN: char = '\u{E581}';
    pub const ICON_FA7_TENTS: char = '\u{E582}';
    pub const ICON_FA7_TOILET_PORTABLE: char = '\u{E583}';
    pub const ICON_FA7_TOILETS_PORTABLE: char = '\u{E584}';
    pub const ICON_FA7_TOWER_CELL: char = '\u{E585}';
    pub const ICON_FA7_TOWER_OBSERVATION: char = '\u{E586}';
    pub const ICON_FA7_TREE_CITY: char = '\u{E587}';
    pub const ICON_FA7_TROWEL: char = '\u{E589}';
    pub const ICON_FA7_TROWEL_BRICKS: char = '\u{E58A}';
    pub const ICON_FA7_TRUCK_ARROW_RIGHT: char = '\u{E58B}';
    pub const ICON_FA7_TRUCK_DROPLET: char = '\u{E58C}';
    pub const ICON_FA7_TRUCK_FIELD: char = '\u{E58D}';
    pub const ICON_FA7_TRUCK_FIELD_UN: char = '\u{E58E}';
    pub const ICON_FA7_TRUCK_PLANE: char = '\u{E58F}';
    pub const ICON_FA7_USERS_BETWEEN_LINES: char = '\u{E591}';
    pub const ICON_FA7_USERS_LINE: char = '\u{E592}';
    pub const ICON_FA7_USERS_RAYS: char = '\u{E593}';
    pub const ICON_FA7_USERS_RECTANGLE: char = '\u{E594}';
    pub const ICON_FA7_USERS_VIEWFINDER: char = '\u{E595}';
    pub const ICON_FA7_VIAL_CIRCLE_CHECK: char = '\u{E596}';
    pub const ICON_FA7_VIAL_VIRUS: char = '\u{E597}';
    pub const ICON_FA7_WHEAT_AWN_CIRCLE_EXCLAMATION: char = '\u{E598}';
    pub const ICON_FA7_WORM: char = '\u{E599}';
    pub const ICON_FA7_XMARKS_LINES: char = '\u{E59A}';
    pub const ICON_FA7_CHILD_DRESS: char = '\u{E59C}';
    pub const ICON_FA7_CHILD_REACHING: char = '\u{E59D}';
    pub const ICON_FA7_FILE_CIRCLE_CHECK: char = '\u{E5A0}';
    pub const ICON_FA7_FILE_CIRCLE_XMARK: char = '\u{E5A1}';
    pub const ICON_FA7_PERSON_THROUGH_WINDOW: char = '\u{E5A9}';
    pub const ICON_FA7_PLANT_WILT: char = '\u{E5AA}';
    pub const ICON_FA7_STAPLER: char = '\u{E5AF}';
    pub const ICON_FA7_TRAIN_TRAM: char = '\u{E5B4}';
    pub const ICON_FA7_TABLE_CELLS_COLUMN_LOCK: char = '\u{E678}';
    pub const ICON_FA7_TABLE_CELLS_ROW_LOCK: char = '\u{E67A}';
    pub const ICON_FA7_WEB_AWESOME: char = '\u{E682}';
    pub const ICON_FA7_THUMBTACK_SLASH: char = '\u{E68F}';
    pub const ICON_FA7_TABLE_CELLS_ROW_UNLOCK: char = '\u{E691}';
    pub const ICON_FA7_CHART_DIAGRAM: char = '\u{E695}';
    pub const ICON_FA7_COMMENT_NODES: char = '\u{E696}';
    pub const ICON_FA7_FILE_FRAGMENT: char = '\u{E697}';
    pub const ICON_FA7_FILE_HALF_DASHED: char = '\u{E698}';
    pub const ICON_FA7_HEXAGON_NODES: char = '\u{E699}';
    pub const ICON_FA7_HEXAGON_NODES_BOLT: char = '\u{E69A}';
    pub const ICON_FA7_SQUARE_BINARY: char = '\u{E69B}';
    pub const ICON_FA7_PENTAGON: char = '\u{E790}';
    pub const ICON_FA7_NON_BINARY: char = '\u{E807}';
    pub const ICON_FA7_SPIRAL: char = '\u{E80A}';
    pub const ICON_FA7_PICTURE_IN_PICTURE: char = '\u{E80B}';
    pub const ICON_FA7_MOBILE_VIBRATE: char = '\u{E816}';
    pub const ICON_FA7_SINGLE_QUOTE_LEFT: char = '\u{E81B}';
    pub const ICON_FA7_SINGLE_QUOTE_RIGHT: char = '\u{E81C}';
    pub const ICON_FA7_BUS_SIDE: char = '\u{E81D}';
    pub const ICON_FA7_SEPTAGON: char = '\u{E820}';
    pub const ICON_FA7_AQUARIUS: char = '\u{E845}';
    pub const ICON_FA7_ARIES: char = '\u{E846}';
    pub const ICON_FA7_CANCER: char = '\u{E847}';
    pub const ICON_FA7_CAPRICORN: char = '\u{E848}';
    pub const ICON_FA7_GEMINI: char = '\u{E849}';
    pub const ICON_FA7_LEO: char = '\u{E84A}';
    pub const ICON_FA7_LIBRA: char = '\u{E84B}';
    pub const ICON_FA7_PISCES: char = '\u{E84C}';
    pub const ICON_FA7_SAGITTARIUS: char = '\u{E84D}';
    pub const ICON_FA7_SCORPIO: char = '\u{E84E}';
    pub const ICON_FA7_TAURUS: char = '\u{E84F}';
    pub const ICON_FA7_VIRGO: char = '\u{E850}';
    pub const ICON_FA7_MARTINI_GLASS_EMPTY: char = '\u{F000}';
    pub const ICON_FA7_MUSIC: char = '\u{F001}';
    pub const ICON_FA7_MAGNIFYING_GLASS: char = '\u{F002}';
    pub const ICON_FA7_HEART: char = '\u{F004}';
    pub const ICON_FA7_STAR: char = '\u{F005}';
    pub const ICON_FA7_USER: char = '\u{F007}';
    pub const ICON_FA7_FILM: char = '\u{F008}';
    pub const ICON_FA7_TABLE_CELLS_LARGE: char = '\u{F009}';
    pub const ICON_FA7_TABLE_CELLS: char = '\u{F00A}';
    pub const ICON_FA7_TABLE_LIST: char = '\u{F00B}';
    pub const ICON_FA7_CHECK: char = '\u{F00C}';
    pub const ICON_FA7_XMARK: char = '\u{F00D}';
    pub const ICON_FA7_MAGNIFYING_GLASS_PLUS: char = '\u{F00E}';
    pub const ICON_FA7_MAGNIFYING_GLASS_MINUS: char = '\u{F010}';
    pub const ICON_FA7_POWER_OFF: char = '\u{F011}';
    pub const ICON_FA7_SIGNAL: char = '\u{F012}';
    pub const ICON_FA7_GEAR: char = '\u{F013}';
    pub const ICON_FA7_HOUSE: char = '\u{F015}';
    pub const ICON_FA7_CLOCK: char = '\u{F017}';
    pub const ICON_FA7_ROAD: char = '\u{F018}';
    pub const ICON_FA7_DOWNLOAD: char = '\u{F019}';
    pub const ICON_FA7_INBOX: char = '\u{F01C}';
    pub const ICON_FA7_ARROW_ROTATE_RIGHT: char = '\u{F01E}';
    pub const ICON_FA7_ARROWS_ROTATE: char = '\u{F021}';
    pub const ICON_FA7_RECTANGLE_LIST: char = '\u{F022}';
    pub const ICON_FA7_LOCK: char = '\u{F023}';
    pub const ICON_FA7_FLAG: char = '\u{F024}';
    pub const ICON_FA7_HEADPHONES: char = '\u{F025}';
    pub const ICON_FA7_VOLUME_OFF: char = '\u{F026}';
    pub const ICON_FA7_VOLUME_LOW: char = '\u{F027}';
    pub const ICON_FA7_VOLUME_HIGH: char = '\u{F028}';
    pub const ICON_FA7_QRCODE: char = '\u{F029}';
    pub const ICON_FA7_BARCODE: char = '\u{F02A}';
    pub const ICON_FA7_TAG: char = '\u{F02B}';
    pub const ICON_FA7_TAGS: char = '\u{F02C}';
    pub const ICON_FA7_BOOK: char = '\u{F02D}';
    pub const ICON_FA7_BOOKMARK: char = '\u{F02E}';
    pub const ICON_FA7_PRINT: char = '\u{F02F}';
    pub const ICON_FA7_CAMERA: char = '\u{F030}';
    pub const ICON_FA7_FONT: char = '\u{F031}';
    pub const ICON_FA7_BOLD: char = '\u{F032}';
    pub const ICON_FA7_ITALIC: char = '\u{F033}';
    pub const ICON_FA7_TEXT_HEIGHT: char = '\u{F034}';
    pub const ICON_FA7_TEXT_WIDTH: char = '\u{F035}';
    pub const ICON_FA7_ALIGN_LEFT: char = '\u{F036}';
    pub const ICON_FA7_ALIGN_CENTER: char = '\u{F037}';
    pub const ICON_FA7_ALIGN_RIGHT: char = '\u{F038}';
    pub const ICON_FA7_ALIGN_JUSTIFY: char = '\u{F039}';
    pub const ICON_FA7_LIST: char = '\u{F03A}';
    pub const ICON_FA7_OUTDENT: char = '\u{F03B}';
    pub const ICON_FA7_INDENT: char = '\u{F03C}';
    pub const ICON_FA7_VIDEO: char = '\u{F03D}';
    pub const ICON_FA7_IMAGE: char = '\u{F03E}';
    pub const ICON_FA7_LOCATION_PIN: char = '\u{F041}';
    pub const ICON_FA7_CIRCLE_HALF_STROKE: char = '\u{F042}';
    pub const ICON_FA7_DROPLET: char = '\u{F043}';
    pub const ICON_FA7_PEN_TO_SQUARE: char = '\u{F044}';
    pub const ICON_FA7_ARROWS_UP_DOWN_LEFT_RIGHT: char = '\u{F047}';
    pub const ICON_FA7_BACKWARD_STEP: char = '\u{F048}';
    pub const ICON_FA7_BACKWARD_FAST: char = '\u{F049}';
    pub const ICON_FA7_BACKWARD: char = '\u{F04A}';
    pub const ICON_FA7_PLAY: char = '\u{F04B}';
    pub const ICON_FA7_PAUSE: char = '\u{F04C}';
    pub const ICON_FA7_STOP: char = '\u{F04D}';
    pub const ICON_FA7_FORWARD: char = '\u{F04E}';
    pub const ICON_FA7_FORWARD_FAST: char = '\u{F050}';
    pub const ICON_FA7_FORWARD_STEP: char = '\u{F051}';
    pub const ICON_FA7_EJECT: char = '\u{F052}';
    pub const ICON_FA7_CHEVRON_LEFT: char = '\u{F053}';
    pub const ICON_FA7_CHEVRON_RIGHT: char = '\u{F054}';
    pub const ICON_FA7_CIRCLE_PLUS: char = '\u{F055}';
    pub const ICON_FA7_CIRCLE_MINUS: char = '\u{F056}';
    pub const ICON_FA7_CIRCLE_XMARK: char = '\u{F057}';
    pub const ICON_FA7_CIRCLE_CHECK: char = '\u{F058}';
    pub const ICON_FA7_CIRCLE_QUESTION: char = '\u{F059}';
    pub const ICON_FA7_CIRCLE_INFO: char = '\u{F05A}';
    pub const ICON_FA7_CROSSHAIRS: char = '\u{F05B}';
    pub const ICON_FA7_BAN: char = '\u{F05E}';
    pub const ICON_FA7_ARROW_LEFT: char = '\u{F060}';
    pub const ICON_FA7_ARROW_RIGHT: char = '\u{F061}';
    pub const ICON_FA7_ARROW_UP: char = '\u{F062}';
    pub const ICON_FA7_ARROW_DOWN: char = '\u{F063}';
    pub const ICON_FA7_SHARE: char = '\u{F064}';
    pub const ICON_FA7_EXPAND: char = '\u{F065}';
    pub const ICON_FA7_COMPRESS: char = '\u{F066}';
    pub const ICON_FA7_MINUS: char = '\u{F068}';
    pub const ICON_FA7_CIRCLE_EXCLAMATION: char = '\u{F06A}';
    pub const ICON_FA7_GIFT: char = '\u{F06B}';
    pub const ICON_FA7_LEAF: char = '\u{F06C}';
    pub const ICON_FA7_FIRE: char = '\u{F06D}';
    pub const ICON_FA7_EYE: char = '\u{F06E}';
    pub const ICON_FA7_EYE_SLASH: char = '\u{F070}';
    pub const ICON_FA7_TRIANGLE_EXCLAMATION: char = '\u{F071}';
    pub const ICON_FA7_PLANE: char = '\u{F072}';
    pub const ICON_FA7_CALENDAR_DAYS: char = '\u{F073}';
    pub const ICON_FA7_SHUFFLE: char = '\u{F074}';
    pub const ICON_FA7_COMMENT: char = '\u{F075}';
    pub const ICON_FA7_MAGNET: char = '\u{F076}';
    pub const ICON_FA7_CHEVRON_UP: char = '\u{F077}';
    pub const ICON_FA7_CHEVRON_DOWN: char = '\u{F078}';
    pub const ICON_FA7_RETWEET: char = '\u{F079}';
    pub const ICON_FA7_CART_SHOPPING: char = '\u{F07A}';
    pub const ICON_FA7_FOLDER: char = '\u{F07B}';
    pub const ICON_FA7_FOLDER_OPEN: char = '\u{F07C}';
    pub const ICON_FA7_ARROWS_UP_DOWN: char = '\u{F07D}';
    pub const ICON_FA7_ARROWS_LEFT_RIGHT: char = '\u{F07E}';
    pub const ICON_FA7_CHART_BAR: char = '\u{F080}';
    pub const ICON_FA7_CAMERA_RETRO: char = '\u{F083}';
    pub const ICON_FA7_KEY: char = '\u{F084}';
    pub const ICON_FA7_GEARS: char = '\u{F085}';
    pub const ICON_FA7_COMMENTS: char = '\u{F086}';
    pub const ICON_FA7_STAR_HALF: char = '\u{F089}';
    pub const ICON_FA7_ARROW_RIGHT_FROM_BRACKET: char = '\u{F08B}';
    pub const ICON_FA7_THUMBTACK: char = '\u{F08D}';
    pub const ICON_FA7_ARROW_UP_RIGHT_FROM_SQUARE: char = '\u{F08E}';
    pub const ICON_FA7_ARROW_RIGHT_TO_BRACKET: char = '\u{F090}';
    pub const ICON_FA7_TROPHY: char = '\u{F091}';
    pub const ICON_FA7_UPLOAD: char = '\u{F093}';
    pub const ICON_FA7_LEMON: char = '\u{F094}';
    pub const ICON_FA7_PHONE: char = '\u{F095}';
    pub const ICON_FA7_SQUARE_PHONE: char = '\u{F098}';
    pub const ICON_FA7_UNLOCK: char = '\u{F09C}';
    pub const ICON_FA7_CREDIT_CARD: char = '\u{F09D}';
    pub const ICON_FA7_RSS: char = '\u{F09E}';
    pub const ICON_FA7_HARD_DRIVE: char = '\u{F0A0}';
    pub const ICON_FA7_BULLHORN: char = '\u{F0A1}';
    pub const ICON_FA7_CERTIFICATE: char = '\u{F0A3}';
    pub const ICON_FA7_HAND_POINT_RIGHT: char = '\u{F0A4}';
    pub const ICON_FA7_HAND_POINT_LEFT: char = '\u{F0A5}';
    pub const ICON_FA7_HAND_POINT_UP: char = '\u{F0A6}';
    pub const ICON_FA7_HAND_POINT_DOWN: char = '\u{F0A7}';
    pub const ICON_FA7_CIRCLE_ARROW_LEFT: char = '\u{F0A8}';
    pub const ICON_FA7_CIRCLE_ARROW_RIGHT: char = '\u{F0A9}';
    pub const ICON_FA7_CIRCLE_ARROW_UP: char = '\u{F0AA}';
    pub const ICON_FA7_CIRCLE_ARROW_DOWN: char = '\u{F0AB}';
    pub const ICON_FA7_GLOBE: char = '\u{F0AC}';
    pub const ICON_FA7_WRENCH: char = '\u{F0AD}';
    pub const ICON_FA7_LIST_CHECK: char = '\u{F0AE}';
    pub const ICON_FA7_FILTER: char = '\u{F0B0}';
    pub const ICON_FA7_BRIEFCASE: char = '\u{F0B1}';
    pub const ICON_FA7_UP_DOWN_LEFT_RIGHT: char = '\u{F0B2}';
    pub const ICON_FA7_USERS: char = '\u{F0C0}';
    pub const ICON_FA7_LINK: char = '\u{F0C1}';
    pub const ICON_FA7_CLOUD: char = '\u{F0C2}';
    pub const ICON_FA7_FLASK: char = '\u{F0C3}';
    pub const ICON_FA7_SCISSORS: char = '\u{F0C4}';
    pub const ICON_FA7_COPY: char = '\u{F0C5}';
    pub const ICON_FA7_PAPERCLIP: char = '\u{F0C6}';
    pub const ICON_FA7_FLOPPY_DISK: char = '\u{F0C7}';
    pub const ICON_FA7_SQUARE: char = '\u{F0C8}';
    pub const ICON_FA7_BARS: char = '\u{F0C9}';
    pub const ICON_FA7_LIST_UL: char = '\u{F0CA}';
    pub const ICON_FA7_LIST_OL: char = '\u{F0CB}';
    pub const ICON_FA7_STRIKETHROUGH: char = '\u{F0CC}';
    pub const ICON_FA7_UNDERLINE: char = '\u{F0CD}';
    pub const ICON_FA7_TABLE: char = '\u{F0CE}';
    pub const ICON_FA7_WAND_MAGIC: char = '\u{F0D0}';
    pub const ICON_FA7_TRUCK: char = '\u{F0D1}';
    pub const ICON_FA7_MONEY_BILL: char = '\u{F0D6}';
    pub const ICON_FA7_CARET_DOWN: char = '\u{F0D7}';
    pub const ICON_FA7_CARET_UP: char = '\u{F0D8}';
    pub const ICON_FA7_CARET_LEFT: char = '\u{F0D9}';
    pub const ICON_FA7_CARET_RIGHT: char = '\u{F0DA}';
    pub const ICON_FA7_TABLE_COLUMNS: char = '\u{F0DB}';
    pub const ICON_FA7_SORT: char = '\u{F0DC}';
    pub const ICON_FA7_SORT_DOWN: char = '\u{F0DD}';
    pub const ICON_FA7_SORT_UP: char = '\u{F0DE}';
    pub const ICON_FA7_ENVELOPE: char = '\u{F0E0}';
    pub const ICON_FA7_ARROW_ROTATE_LEFT: char = '\u{F0E2}';
    pub const ICON_FA7_GAVEL: char = '\u{F0E3}';
    pub const ICON_FA7_BOLT: char = '\u{F0E7}';
    pub const ICON_FA7_SITEMAP: char = '\u{F0E8}';
    pub const ICON_FA7_UMBRELLA: char = '\u{F0E9}';
    pub const ICON_FA7_PASTE: char = '\u{F0EA}';
    pub const ICON_FA7_LIGHTBULB: char = '\u{F0EB}';
    pub const ICON_FA7_ARROW_RIGHT_ARROW_LEFT: char = '\u{F0EC}';
    pub const ICON_FA7_CLOUD_ARROW_DOWN: char = '\u{F0ED}';
    pub const ICON_FA7_CLOUD_ARROW_UP: char = '\u{F0EE}';
    pub const ICON_FA7_USER_DOCTOR: char = '\u{F0F0}';
    pub const ICON_FA7_STETHOSCOPE: char = '\u{F0F1}';
    pub const ICON_FA7_SUITCASE: char = '\u{F0F2}';
    pub const ICON_FA7_BELL: char = '\u{F0F3}';
    pub const ICON_FA7_MUG_SAUCER: char = '\u{F0F4}';
    pub const ICON_FA7_HOSPITAL: char = '\u{F0F8}';
    pub const ICON_FA7_TRUCK_MEDICAL: char = '\u{F0F9}';
    pub const ICON_FA7_SUITCASE_MEDICAL: char = '\u{F0FA}';
    pub const ICON_FA7_JET_FIGHTER: char = '\u{F0FB}';
    pub const ICON_FA7_BEER_MUG_EMPTY: char = '\u{F0FC}';
    pub const ICON_FA7_SQUARE_H: char = '\u{F0FD}';
    pub const ICON_FA7_SQUARE_PLUS: char = '\u{F0FE}';
    pub const ICON_FA7_ANGLES_LEFT: char = '\u{F100}';
    pub const ICON_FA7_ANGLES_RIGHT: char = '\u{F101}';
    pub const ICON_FA7_ANGLES_UP: char = '\u{F102}';
    pub const ICON_FA7_ANGLES_DOWN: char = '\u{F103}';
    pub const ICON_FA7_ANGLE_LEFT: char = '\u{F104}';
    pub const ICON_FA7_ANGLE_RIGHT: char = '\u{F105}';
    pub const ICON_FA7_ANGLE_UP: char = '\u{F106}';
    pub const ICON_FA7_ANGLE_DOWN: char = '\u{F107}';
    pub const ICON_FA7_LAPTOP: char = '\u{F109}';
    pub const ICON_FA7_TABLET_BUTTON: char = '\u{F10A}';
    pub const ICON_FA7_MOBILE_BUTTON: char = '\u{F10B}';
    pub const ICON_FA7_QUOTE_LEFT: char = '\u{F10D}';
    pub const ICON_FA7_QUOTE_RIGHT: char = '\u{F10E}';
    pub const ICON_FA7_SPINNER: char = '\u{F110}';
    pub const ICON_FA7_CIRCLE: char = '\u{F111}';
    pub const ICON_FA7_FACE_SMILE: char = '\u{F118}';
    pub const ICON_FA7_FACE_FROWN: char = '\u{F119}';
    pub const ICON_FA7_FACE_MEH: char = '\u{F11A}';
    pub const ICON_FA7_GAMEPAD: char = '\u{F11B}';
    pub const ICON_FA7_KEYBOARD: char = '\u{F11C}';
    pub const ICON_FA7_FLAG_CHECKERED: char = '\u{F11E}';
    pub const ICON_FA7_TERMINAL: char = '\u{F120}';
    pub const ICON_FA7_CODE: char = '\u{F121}';
    pub const ICON_FA7_REPLY_ALL: char = '\u{F122}';
    pub const ICON_FA7_LOCATION_ARROW: char = '\u{F124}';
    pub const ICON_FA7_CROP: char = '\u{F125}';
    pub const ICON_FA7_CODE_BRANCH: char = '\u{F126}';
    pub const ICON_FA7_LINK_SLASH: char = '\u{F127}';
    pub const ICON_FA7_INFO: char = '\u{F129}';
    pub const ICON_FA7_SUPERSCRIPT: char = '\u{F12B}';
    pub const ICON_FA7_SUBSCRIPT: char = '\u{F12C}';
    pub const ICON_FA7_ERASER: char = '\u{F12D}';
    pub const ICON_FA7_PUZZLE_PIECE: char = '\u{F12E}';
    pub const ICON_FA7_MICROPHONE: char = '\u{F130}';
    pub const ICON_FA7_MICROPHONE_SLASH: char = '\u{F131}';
    pub const ICON_FA7_SHIELD: char = '\u{F132}';
    pub const ICON_FA7_CALENDAR: char = '\u{F133}';
    pub const ICON_FA7_FIRE_EXTINGUISHER: char = '\u{F134}';
    pub const ICON_FA7_ROCKET: char = '\u{F135}';
    pub const ICON_FA7_CIRCLE_CHEVRON_LEFT: char = '\u{F137}';
    pub const ICON_FA7_CIRCLE_CHEVRON_RIGHT: char = '\u{F138}';
    pub const ICON_FA7_CIRCLE_CHEVRON_UP: char = '\u{F139}';
    pub const ICON_FA7_CIRCLE_CHEVRON_DOWN: char = '\u{F13A}';
    pub const ICON_FA7_ANCHOR: char = '\u{F13D}';
    pub const ICON_FA7_UNLOCK_KEYHOLE: char = '\u{F13E}';
    pub const ICON_FA7_BULLSEYE: char = '\u{F140}';
    pub const ICON_FA7_ELLIPSIS: char = '\u{F141}';
    pub const ICON_FA7_ELLIPSIS_VERTICAL: char = '\u{F142}';
    pub const ICON_FA7_SQUARE_RSS: char = '\u{F143}';
    pub const ICON_FA7_CIRCLE_PLAY: char = '\u{F144}';
    pub const ICON_FA7_TICKET: char = '\u{F145}';
    pub const ICON_FA7_SQUARE_MINUS: char = '\u{F146}';
    pub const ICON_FA7_ARROW_TURN_UP: char = '\u{F148}';
    pub const ICON_FA7_ARROW_TURN_DOWN: char = '\u{F149}';
    pub const ICON_FA7_SQUARE_CHECK: char = '\u{F14A}';
    pub const ICON_FA7_SQUARE_PEN: char = '\u{F14B}';
    pub const ICON_FA7_SQUARE_ARROW_UP_RIGHT: char = '\u{F14C}';
    pub const ICON_FA7_SHARE_FROM_SQUARE: char = '\u{F14D}';
    pub const ICON_FA7_COMPASS: char = '\u{F14E}';
    pub const ICON_FA7_SQUARE_CARET_DOWN: char = '\u{F150}';
    pub const ICON_FA7_SQUARE_CARET_UP: char = '\u{F151}';
    pub const ICON_FA7_SQUARE_CARET_RIGHT: char = '\u{F152}';
    pub const ICON_FA7_EURO_SIGN: char = '\u{F153}';
    pub const ICON_FA7_STERLING_SIGN: char = '\u{F154}';
    pub const ICON_FA7_RUPEE_SIGN: char = '\u{F156}';
    pub const ICON_FA7_YEN_SIGN: char = '\u{F157}';
    pub const ICON_FA7_RUBLE_SIGN: char = '\u{F158}';
    pub const ICON_FA7_WON_SIGN: char = '\u{F159}';
    pub const ICON_FA7_FILE: char = '\u{F15B}';
    pub const ICON_FA7_FILE_LINES: char = '\u{F15C}';
    pub const ICON_FA7_ARROW_DOWN_A_Z: char = '\u{F15D}';
    pub const ICON_FA7_ARROW_UP_A_Z: char = '\u{F15E}';
    pub const ICON_FA7_ARROW_DOWN_WIDE_SHORT: char = '\u{F160}';
    pub const ICON_FA7_ARROW_UP_WIDE_SHORT: char = '\u{F161}';
    pub const ICON_FA7_ARROW_DOWN_1_9: char = '\u{F162}';
    pub const ICON_FA7_ARROW_UP_1_9: char = '\u{F163}';
    pub const ICON_FA7_THUMBS_UP: char = '\u{F164}';
    pub const ICON_FA7_THUMBS_DOWN: char = '\u{F165}';
    pub const ICON_FA7_ARROW_DOWN_LONG: char = '\u{F175}';
    pub const ICON_FA7_ARROW_UP_LONG: char = '\u{F176}';
    pub const ICON_FA7_ARROW_LEFT_LONG: char = '\u{F177}';
    pub const ICON_FA7_ARROW_RIGHT_LONG: char = '\u{F178}';
    pub const ICON_FA7_PERSON_DRESS: char = '\u{F182}';
    pub const ICON_FA7_PERSON: char = '\u{F183}';
    pub const ICON_FA7_SUN: char = '\u{F185}';
    pub const ICON_FA7_MOON: char = '\u{F186}';
    pub const ICON_FA7_BOX_ARCHIVE: char = '\u{F187}';
    pub const ICON_FA7_BUG: char = '\u{F188}';
    pub const ICON_FA7_SQUARE_CARET_LEFT: char = '\u{F191}';
    pub const ICON_FA7_CIRCLE_DOT: char = '\u{F192}';
    pub const ICON_FA7_WHEELCHAIR: char = '\u{F193}';
    pub const ICON_FA7_LIRA_SIGN: char = '\u{F195}';
    pub const ICON_FA7_SHUTTLE_SPACE: char = '\u{F197}';
    pub const ICON_FA7_SQUARE_ENVELOPE: char = '\u{F199}';
    pub const ICON_FA7_BUILDING_COLUMNS: char = '\u{F19C}';
    pub const ICON_FA7_GRADUATION_CAP: char = '\u{F19D}';
    pub const ICON_FA7_LANGUAGE: char = '\u{F1AB}';
    pub const ICON_FA7_FAX: char = '\u{F1AC}';
    pub const ICON_FA7_BUILDING: char = '\u{F1AD}';
    pub const ICON_FA7_CHILD: char = '\u{F1AE}';
    pub const ICON_FA7_PAW: char = '\u{F1B0}';
    pub const ICON_FA7_CUBE: char = '\u{F1B2}';
    pub const ICON_FA7_CUBES: char = '\u{F1B3}';
    pub const ICON_FA7_RECYCLE: char = '\u{F1B8}';
    pub const ICON_FA7_CAR: char = '\u{F1B9}';
    pub const ICON_FA7_TAXI: char = '\u{F1BA}';
    pub const ICON_FA7_TREE: char = '\u{F1BB}';
    pub const ICON_FA7_DATABASE: char = '\u{F1C0}';
    pub const ICON_FA7_FILE_PDF: char = '\u{F1C1}';
    pub const ICON_FA7_FILE_WORD: char = '\u{F1C2}';
    pub const ICON_FA7_FILE_EXCEL: char = '\u{F1C3}';
    pub const ICON_FA7_FILE_POWERPOINT: char = '\u{F1C4}';
    pub const ICON_FA7_FILE_IMAGE: char = '\u{F1C5}';
    pub const ICON_FA7_FILE_ZIPPER: char = '\u{F1C6}';
    pub const ICON_FA7_FILE_AUDIO: char = '\u{F1C7}';
    pub const ICON_FA7_FILE_VIDEO: char = '\u{F1C8}';
    pub const ICON_FA7_FILE_CODE: char = '\u{F1C9}';
    pub const ICON_FA7_LIFE_RING: char = '\u{F1CD}';
    pub const ICON_FA7_CIRCLE_NOTCH: char = '\u{F1CE}';
    pub const ICON_FA7_PAPER_PLANE: char = '\u{F1D8}';
    pub const ICON_FA7_CLOCK_ROTATE_LEFT: char = '\u{F1DA}';
    pub const ICON_FA7_HEADING: char = '\u{F1DC}';
    pub const ICON_FA7_PARAGRAPH: char = '\u{F1DD}';
    pub const ICON_FA7_SLIDERS: char = '\u{F1DE}';
    pub const ICON_FA7_SHARE_NODES: char = '\u{F1E0}';
    pub const ICON_FA7_SQUARE_SHARE_NODES: char = '\u{F1E1}';
    pub const ICON_FA7_BOMB: char = '\u{F1E2}';
    pub const ICON_FA7_FUTBOL: char = '\u{F1E3}';
    pub const ICON_FA7_TTY: char = '\u{F1E4}';
    pub const ICON_FA7_BINOCULARS: char = '\u{F1E5}';
    pub const ICON_FA7_PLUG: char = '\u{F1E6}';
    pub const ICON_FA7_NEWSPAPER: char = '\u{F1EA}';
    pub const ICON_FA7_WIFI: char = '\u{F1EB}';
    pub const ICON_FA7_CALCULATOR: char = '\u{F1EC}';
    pub const ICON_FA7_BELL_SLASH: char = '\u{F1F6}';
    pub const ICON_FA7_TRASH: char = '\u{F1F8}';
    pub const ICON_FA7_COPYRIGHT: char = '\u{F1F9}';
    pub const ICON_FA7_EYE_DROPPER: char = '\u{F1FB}';
    pub const ICON_FA7_PAINTBRUSH: char = '\u{F1FC}';
    pub const ICON_FA7_CAKE_CANDLES: char = '\u{F1FD}';
    pub const ICON_FA7_CHART_AREA: char = '\u{F1FE}';
    pub const ICON_FA7_CHART_PIE: char = '\u{F200}';
    pub const ICON_FA7_CHART_LINE: char = '\u{F201}';
    pub const ICON_FA7_TOGGLE_OFF: char = '\u{F204}';
    pub const ICON_FA7_TOGGLE_ON: char = '\u{F205}';
    pub const ICON_FA7_BICYCLE: char = '\u{F206}';
    pub const ICON_FA7_BUS: char = '\u{F207}';
    pub const ICON_FA7_CLOSED_CAPTIONING: char = '\u{F20A}';
    pub const ICON_FA7_SHEKEL_SIGN: char = '\u{F20B}';
    pub const ICON_FA7_CART_PLUS: char = '\u{F217}';
    pub const ICON_FA7_CART_ARROW_DOWN: char = '\u{F218}';
    pub const ICON_FA7_DIAMOND: char = '\u{F219}';
    pub const ICON_FA7_SHIP: char = '\u{F21A}';
    pub const ICON_FA7_USER_SECRET: char = '\u{F21B}';
    pub const ICON_FA7_MOTORCYCLE: char = '\u{F21C}';
    pub const ICON_FA7_STREET_VIEW: char = '\u{F21D}';
    pub const ICON_FA7_HEART_PULSE: char = '\u{F21E}';
    pub const ICON_FA7_VENUS: char = '\u{F221}';
    pub const ICON_FA7_MARS: char = '\u{F222}';
    pub const ICON_FA7_MERCURY: char = '\u{F223}';
    pub const ICON_FA7_MARS_AND_VENUS: char = '\u{F224}';
    pub const ICON_FA7_TRANSGENDER: char = '\u{F225}';
    pub const ICON_FA7_VENUS_DOUBLE: char = '\u{F226}';
    pub const ICON_FA7_MARS_DOUBLE: char = '\u{F227}';
    pub const ICON_FA7_VENUS_MARS: char = '\u{F228}';
    pub const ICON_FA7_MARS_STROKE: char = '\u{F229}';
    pub const ICON_FA7_MARS_STROKE_UP: char = '\u{F22A}';
    pub const ICON_FA7_MARS_STROKE_RIGHT: char = '\u{F22B}';
    pub const ICON_FA7_NEUTER: char = '\u{F22C}';
    pub const ICON_FA7_GENDERLESS: char = '\u{F22D}';
    pub const ICON_FA7_SERVER: char = '\u{F233}';
    pub const ICON_FA7_USER_PLUS: char = '\u{F234}';
    pub const ICON_FA7_USER_XMARK: char = '\u{F235}';
    pub const ICON_FA7_BED: char = '\u{F236}';
    pub const ICON_FA7_TRAIN: char = '\u{F238}';
    pub const ICON_FA7_TRAIN_SUBWAY: char = '\u{F239}';
    pub const ICON_FA7_BATTERY_FULL: char = '\u{F240}';
    pub const ICON_FA7_BATTERY_THREE_QUARTERS: char = '\u{F241}';
    pub const ICON_FA7_BATTERY_HALF: char = '\u{F242}';
    pub const ICON_FA7_BATTERY_QUARTER: char = '\u{F243}';
    pub const ICON_FA7_BATTERY_EMPTY: char = '\u{F244}';
    pub const ICON_FA7_ARROW_POINTER: char = '\u{F245}';
    pub const ICON_FA7_I_CURSOR: char = '\u{F246}';
    pub const ICON_FA7_OBJECT_GROUP: char = '\u{F247}';
    pub const ICON_FA7_OBJECT_UNGROUP: char = '\u{F248}';
    pub const ICON_FA7_NOTE_STICKY: char = '\u{F249}';
    pub const ICON_FA7_CLONE: char = '\u{F24D}';
    pub const ICON_FA7_SCALE_BALANCED: char = '\u{F24E}';
    pub const ICON_FA7_HOURGLASS_START: char = '\u{F251}';
    pub const ICON_FA7_HOURGLASS_HALF: char = '\u{F252}';
    pub const ICON_FA7_HOURGLASS_END: char = '\u{F253}';
    pub const ICON_FA7_HOURGLASS: char = '\u{F254}';
    pub const ICON_FA7_HAND_BACK_FIST: char = '\u{F255}';
    pub const ICON_FA7_HAND: char = '\u{F256}';
    pub const ICON_FA7_HAND_SCISSORS: char = '\u{F257}';
    pub const ICON_FA7_HAND_LIZARD: char = '\u{F258}';
    pub const ICON_FA7_HAND_SPOCK: char = '\u{F259}';
    pub const ICON_FA7_HAND_POINTER: char = '\u{F25A}';
    pub const ICON_FA7_HAND_PEACE: char = '\u{F25B}';
    pub const ICON_FA7_TRADEMARK: char = '\u{F25C}';
    pub const ICON_FA7_REGISTERED: char = '\u{F25D}';
    pub const ICON_FA7_TV: char = '\u{F26C}';
    pub const ICON_FA7_CALENDAR_PLUS: char = '\u{F271}';
    pub const ICON_FA7_CALENDAR_MINUS: char = '\u{F272}';
    pub const ICON_FA7_CALENDAR_XMARK: char = '\u{F273}';
    pub const ICON_FA7_CALENDAR_CHECK: char = '\u{F274}';
    pub const ICON_FA7_INDUSTRY: char = '\u{F275}';
    pub const ICON_FA7_MAP_PIN: char = '\u{F276}';
    pub const ICON_FA7_SIGNS_POST: char = '\u{F277}';
    pub const ICON_FA7_MAP: char = '\u{F279}';
    pub const ICON_FA7_MESSAGE: char = '\u{F27A}';
    pub const ICON_FA7_CIRCLE_PAUSE: char = '\u{F28B}';
    pub const ICON_FA7_CIRCLE_STOP: char = '\u{F28D}';
    pub const ICON_FA7_BAG_SHOPPING: char = '\u{F290}';
    pub const ICON_FA7_BASKET_SHOPPING: char = '\u{F291}';
    pub const ICON_FA7_UNIVERSAL_ACCESS: char = '\u{F29A}';
    pub const ICON_FA7_PERSON_WALKING_WITH_CANE: char = '\u{F29D}';
    pub const ICON_FA7_AUDIO_DESCRIPTION: char = '\u{F29E}';
    pub const ICON_FA7_PHONE_VOLUME: char = '\u{F2A0}';
    pub const ICON_FA7_BRAILLE: char = '\u{F2A1}';
    pub const ICON_FA7_EAR_LISTEN: char = '\u{F2A2}';
    pub const ICON_FA7_HANDS_ASL_INTERPRETING: char = '\u{F2A3}';
    pub const ICON_FA7_EAR_DEAF: char = '\u{F2A4}';
    pub const ICON_FA7_HANDS: char = '\u{F2A7}';
    pub const ICON_FA7_EYE_LOW_VISION: char = '\u{F2A8}';
    pub const ICON_FA7_FONT_AWESOME: char = '\u{F2B4}';
    pub const ICON_FA7_HANDSHAKE: char = '\u{F2B5}';
    pub const ICON_FA7_ENVELOPE_OPEN: char = '\u{F2B6}';
    pub const ICON_FA7_ADDRESS_BOOK: char = '\u{F2B9}';
    pub const ICON_FA7_ADDRESS_CARD: char = '\u{F2BB}';
    pub const ICON_FA7_CIRCLE_USER: char = '\u{F2BD}';
    pub const ICON_FA7_ID_BADGE: char = '\u{F2C1}';
    pub const ICON_FA7_ID_CARD: char = '\u{F2C2}';
    pub const ICON_FA7_TEMPERATURE_FULL: char = '\u{F2C7}';
    pub const ICON_FA7_TEMPERATURE_THREE_QUARTERS: char = '\u{F2C8}';
    pub const ICON_FA7_TEMPERATURE_HALF: char = '\u{F2C9}';
    pub const ICON_FA7_TEMPERATURE_QUARTER: char = '\u{F2CA}';
    pub const ICON_FA7_TEMPERATURE_EMPTY: char = '\u{F2CB}';
    pub const ICON_FA7_SHOWER: char = '\u{F2CC}';
    pub const ICON_FA7_BATH: char = '\u{F2CD}';
    pub const ICON_FA7_PODCAST: char = '\u{F2CE}';
    pub const ICON_FA7_WINDOW_MAXIMIZE: char = '\u{F2D0}';
    pub const ICON_FA7_WINDOW_MINIMIZE: char = '\u{F2D1}';
    pub const ICON_FA7_WINDOW_RESTORE: char = '\u{F2D2}';
    pub const ICON_FA7_SQUARE_XMARK: char = '\u{F2D3}';
    pub const ICON_FA7_MICROCHIP: char = '\u{F2DB}';
    pub const ICON_FA7_SNOWFLAKE: char = '\u{F2DC}';
    pub const ICON_FA7_SPOON: char = '\u{F2E5}';
    pub const ICON_FA7_UTENSILS: char = '\u{F2E7}';
    pub const ICON_FA7_ROTATE_LEFT: char = '\u{F2EA}';
    pub const ICON_FA7_TRASH_CAN: char = '\u{F2ED}';
    pub const ICON_FA7_ROTATE: char = '\u{F2F1}';
    pub const ICON_FA7_STOPWATCH: char = '\u{F2F2}';
    pub const ICON_FA7_RIGHT_FROM_BRACKET: char = '\u{F2F5}';
    pub const ICON_FA7_RIGHT_TO_BRACKET: char = '\u{F2F6}';
    pub const ICON_FA7_ROTATE_RIGHT: char = '\u{F2F9}';
    pub const ICON_FA7_POO: char = '\u{F2FE}';
    pub const ICON_FA7_IMAGES: char = '\u{F302}';
    pub const ICON_FA7_PENCIL: char = '\u{F303}';
    pub const ICON_FA7_PEN: char = '\u{F304}';
    pub const ICON_FA7_PEN_CLIP: char = '\u{F305}';
    pub const ICON_FA7_OCTAGON: char = '\u{F306}';
    pub const ICON_FA7_DOWN_LONG: char = '\u{F309}';
    pub const ICON_FA7_LEFT_LONG: char = '\u{F30A}';
    pub const ICON_FA7_RIGHT_LONG: char = '\u{F30B}';
    pub const ICON_FA7_UP_LONG: char = '\u{F30C}';
    pub const ICON_FA7_HEXAGON: char = '\u{F312}';
    pub const ICON_FA7_FILE_PEN: char = '\u{F31C}';
    pub const ICON_FA7_MAXIMIZE: char = '\u{F31E}';
    pub const ICON_FA7_CLIPBOARD: char = '\u{F328}';
    pub const ICON_FA7_LEFT_RIGHT: char = '\u{F337}';
    pub const ICON_FA7_UP_DOWN: char = '\u{F338}';
    pub const ICON_FA7_ALARM_CLOCK: char = '\u{F34E}';
    pub const ICON_FA7_CIRCLE_DOWN: char = '\u{F358}';
    pub const ICON_FA7_CIRCLE_LEFT: char = '\u{F359}';
    pub const ICON_FA7_CIRCLE_RIGHT: char = '\u{F35A}';
    pub const ICON_FA7_CIRCLE_UP: char = '\u{F35B}';
    pub const ICON_FA7_UP_RIGHT_FROM_SQUARE: char = '\u{F35D}';
    pub const ICON_FA7_SQUARE_UP_RIGHT: char = '\u{F360}';
    pub const ICON_FA7_RIGHT_LEFT: char = '\u{F362}';
    pub const ICON_FA7_REPEAT: char = '\u{F363}';
    pub const ICON_FA7_CODE_COMMIT: char = '\u{F386}';
    pub const ICON_FA7_CODE_MERGE: char = '\u{F387}';
    pub const ICON_FA7_DESKTOP: char = '\u{F390}';
    pub const ICON_FA7_GEM: char = '\u{F3A5}';
    pub const ICON_FA7_TURN_DOWN: char = '\u{F3BE}';
    pub const ICON_FA7_TURN_UP: char = '\u{F3BF}';
    pub const ICON_FA7_LOCK_OPEN: char = '\u{F3C1}';
    pub const ICON_FA7_LOCATION_DOT: char = '\u{F3C5}';
    pub const ICON_FA7_MICROPHONE_LINES: char = '\u{F3C9}';
    pub const ICON_FA7_MOBILE_SCREEN_BUTTON: char = '\u{F3CD}';
    pub const ICON_FA7_MOBILE: char = '\u{F3CE}';
    pub const ICON_FA7_MOBILE_SCREEN: char = '\u{F3CF}';
    pub const ICON_FA7_MONEY_BILL_1: char = '\u{F3D1}';
    pub const ICON_FA7_PHONE_SLASH: char = '\u{F3DD}';
    pub const ICON_FA7_IMAGE_PORTRAIT: char = '\u{F3E0}';
    pub const ICON_FA7_REPLY: char = '\u{F3E5}';
    pub const ICON_FA7_SHIELD_HALVED: char = '\u{F3ED}';
    pub const ICON_FA7_TABLET_SCREEN_BUTTON: char = '\u{F3FA}';
    pub const ICON_FA7_TABLET: char = '\u{F3FB}';
    pub const ICON_FA7_TICKET_SIMPLE: char = '\u{F3FF}';
    pub const ICON_FA7_RECTANGLE_XMARK: char = '\u{F410}';
    pub const ICON_FA7_DOWN_LEFT_AND_UP_RIGHT_TO_CENTER: char = '\u{F422}';
    pub const ICON_FA7_UP_RIGHT_AND_DOWN_LEFT_FROM_CENTER: char = '\u{F424}';
    pub const ICON_FA7_BASEBALL_BAT_BALL: char = '\u{F432}';
    pub const ICON_FA7_BASEBALL: char = '\u{F433}';
    pub const ICON_FA7_BASKETBALL: char = '\u{F434}';
    pub const ICON_FA7_BOWLING_BALL: char = '\u{F436}';
    pub const ICON_FA7_CHESS: char = '\u{F439}';
    pub const ICON_FA7_CHESS_BISHOP: char = '\u{F43A}';
    pub const ICON_FA7_CHESS_BOARD: char = '\u{F43C}';
    pub const ICON_FA7_CHESS_KING: char = '\u{F43F}';
    pub const ICON_FA7_CHESS_KNIGHT: char = '\u{F441}';
    pub const ICON_FA7_CHESS_PAWN: char = '\u{F443}';
    pub const ICON_FA7_CHESS_QUEEN: char = '\u{F445}';
    pub const ICON_FA7_CHESS_ROOK: char = '\u{F447}';
    pub const ICON_FA7_DUMBBELL: char = '\u{F44B}';
    pub const ICON_FA7_FOOTBALL: char = '\u{F44E}';
    pub const ICON_FA7_GOLF_BALL_TEE: char = '\u{F450}';
    pub const ICON_FA7_HOCKEY_PUCK: char = '\u{F453}';
    pub const ICON_FA7_BROOM_BALL: char = '\u{F458}';
    pub const ICON_FA7_SQUARE_FULL: char = '\u{F45C}';
    pub const ICON_FA7_TABLE_TENNIS_PADDLE_BALL: char = '\u{F45D}';
    pub const ICON_FA7_VOLLEYBALL: char = '\u{F45F}';
    pub const ICON_FA7_HAND_DOTS: char = '\u{F461}';
    pub const ICON_FA7_BANDAGE: char = '\u{F462}';
    pub const ICON_FA7_BOX: char = '\u{F466}';
    pub const ICON_FA7_BOXES_STACKED: char = '\u{F468}';
    pub const ICON_FA7_BRIEFCASE_MEDICAL: char = '\u{F469}';
    pub const ICON_FA7_FIRE_FLAME_SIMPLE: char = '\u{F46A}';
    pub const ICON_FA7_CAPSULES: char = '\u{F46B}';
    pub const ICON_FA7_CLIPBOARD_CHECK: char = '\u{F46C}';
    pub const ICON_FA7_CLIPBOARD_LIST: char = '\u{F46D}';
    pub const ICON_FA7_PERSON_DOTS_FROM_LINE: char = '\u{F470}';
    pub const ICON_FA7_DNA: char = '\u{F471}';
    pub const ICON_FA7_DOLLY: char = '\u{F472}';
    pub const ICON_FA7_CART_FLATBED: char = '\u{F474}';
    pub const ICON_FA7_FILE_MEDICAL: char = '\u{F477}';
    pub const ICON_FA7_FILE_WAVEFORM: char = '\u{F478}';
    pub const ICON_FA7_KIT_MEDICAL: char = '\u{F479}';
    pub const ICON_FA7_CIRCLE_H: char = '\u{F47E}';
    pub const ICON_FA7_ID_CARD_CLIP: char = '\u{F47F}';
    pub const ICON_FA7_NOTES_MEDICAL: char = '\u{F481}';
    pub const ICON_FA7_PALLET: char = '\u{F482}';
    pub const ICON_FA7_PILLS: char = '\u{F484}';
    pub const ICON_FA7_PRESCRIPTION_BOTTLE: char = '\u{F485}';
    pub const ICON_FA7_PRESCRIPTION_BOTTLE_MEDICAL: char = '\u{F486}';
    pub const ICON_FA7_BED_PULSE: char = '\u{F487}';
    pub const ICON_FA7_TRUCK_FAST: char = '\u{F48B}';
    pub const ICON_FA7_SMOKING: char = '\u{F48D}';
    pub const ICON_FA7_SYRINGE: char = '\u{F48E}';
    pub const ICON_FA7_TABLETS: char = '\u{F490}';
    pub const ICON_FA7_THERMOMETER: char = '\u{F491}';
    pub const ICON_FA7_VIAL: char = '\u{F492}';
    pub const ICON_FA7_VIALS: char = '\u{F493}';
    pub const ICON_FA7_WAREHOUSE: char = '\u{F494}';
    pub const ICON_FA7_WEIGHT_SCALE: char = '\u{F496}';
    pub const ICON_FA7_X_RAY: char = '\u{F497}';
    pub const ICON_FA7_BOX_OPEN: char = '\u{F49E}';
    pub const ICON_FA7_COMMENT_DOTS: char = '\u{F4AD}';
    pub const ICON_FA7_COMMENT_SLASH: char = '\u{F4B3}';
    pub const ICON_FA7_COUCH: char = '\u{F4B8}';
    pub const ICON_FA7_CIRCLE_DOLLAR_TO_SLOT: char = '\u{F4B9}';
    pub const ICON_FA7_DOVE: char = '\u{F4BA}';
    pub const ICON_FA7_HAND_HOLDING: char = '\u{F4BD}';
    pub const ICON_FA7_HAND_HOLDING_HEART: char = '\u{F4BE}';
    pub const ICON_FA7_HAND_HOLDING_DOLLAR: char = '\u{F4C0}';
    pub const ICON_FA7_HAND_HOLDING_DROPLET: char = '\u{F4C1}';
    pub const ICON_FA7_HANDS_HOLDING: char = '\u{F4C2}';
    pub const ICON_FA7_HANDSHAKE_ANGLE: char = '\u{F4C4}';
    pub const ICON_FA7_PARACHUTE_BOX: char = '\u{F4CD}';
    pub const ICON_FA7_PEOPLE_CARRY_BOX: char = '\u{F4CE}';
    pub const ICON_FA7_PIGGY_BANK: char = '\u{F4D3}';
    pub const ICON_FA7_RIBBON: char = '\u{F4D6}';
    pub const ICON_FA7_ROUTE: char = '\u{F4D7}';
    pub const ICON_FA7_SEEDLING: char = '\u{F4D8}';
    pub const ICON_FA7_SIGN_HANGING: char = '\u{F4D9}';
    pub const ICON_FA7_FACE_SMILE_WINK: char = '\u{F4DA}';
    pub const ICON_FA7_TAPE: char = '\u{F4DB}';
    pub const ICON_FA7_TRUCK_RAMP_BOX: char = '\u{F4DE}';
    pub const ICON_FA7_TRUCK_MOVING: char = '\u{F4DF}';
    pub const ICON_FA7_VIDEO_SLASH: char = '\u{F4E2}';
    pub const ICON_FA7_WINE_GLASS: char = '\u{F4E3}';
    pub const ICON_FA7_USER_ASTRONAUT: char = '\u{F4FB}';
    pub const ICON_FA7_USER_CHECK: char = '\u{F4FC}';
    pub const ICON_FA7_USER_CLOCK: char = '\u{F4FD}';
    pub const ICON_FA7_USER_GEAR: char = '\u{F4FE}';
    pub const ICON_FA7_USER_PEN: char = '\u{F4FF}';
    pub const ICON_FA7_USER_GROUP: char = '\u{F500}';
    pub const ICON_FA7_USER_GRADUATE: char = '\u{F501}';
    pub const ICON_FA7_USER_LOCK: char = '\u{F502}';
    pub const ICON_FA7_USER_MINUS: char = '\u{F503}';
    pub const ICON_FA7_USER_NINJA: char = '\u{F504}';
    pub const ICON_FA7_USER_SHIELD: char = '\u{F505}';
    pub const ICON_FA7_USER_SLASH: char = '\u{F506}';
    pub const ICON_FA7_USER_TAG: char = '\u{F507}';
    pub const ICON_FA7_USER_TIE: char = '\u{F508}';
    pub const ICON_FA7_USERS_GEAR: char = '\u{F509}';
    pub const ICON_FA7_SCALE_UNBALANCED: char = '\u{F515}';
    pub const ICON_FA7_SCALE_UNBALANCED_FLIP: char = '\u{F516}';
    pub const ICON_FA7_BLENDER: char = '\u{F517}';
    pub const ICON_FA7_BOOK_OPEN: char = '\u{F518}';
    pub const ICON_FA7_TOWER_BROADCAST: char = '\u{F519}';
    pub const ICON_FA7_BROOM: char = '\u{F51A}';
    pub const ICON_FA7_CHALKBOARD: char = '\u{F51B}';
    pub const ICON_FA7_CHALKBOARD_USER: char = '\u{F51C}';
    pub const ICON_FA7_CHURCH: char = '\u{F51D}';
    pub const ICON_FA7_COINS: char = '\u{F51E}';
    pub const ICON_FA7_COMPACT_DISC: char = '\u{F51F}';
    pub const ICON_FA7_CROW: char = '\u{F520}';
    pub const ICON_FA7_CROWN: char = '\u{F521}';
    pub const ICON_FA7_DICE: char = '\u{F522}';
    pub const ICON_FA7_DICE_FIVE: char = '\u{F523}';
    pub const ICON_FA7_DICE_FOUR: char = '\u{F524}';
    pub const ICON_FA7_DICE_ONE: char = '\u{F525}';
    pub const ICON_FA7_DICE_SIX: char = '\u{F526}';
    pub const ICON_FA7_DICE_THREE: char = '\u{F527}';
    pub const ICON_FA7_DICE_TWO: char = '\u{F528}';
    pub const ICON_FA7_DIVIDE: char = '\u{F529}';
    pub const ICON_FA7_DOOR_CLOSED: char = '\u{F52A}';
    pub const ICON_FA7_DOOR_OPEN: char = '\u{F52B}';
    pub const ICON_FA7_FEATHER: char = '\u{F52D}';
    pub const ICON_FA7_FROG: char = '\u{F52E}';
    pub const ICON_FA7_GAS_PUMP: char = '\u{F52F}';
    pub const ICON_FA7_GLASSES: char = '\u{F530}';
    pub const ICON_FA7_GREATER_THAN_EQUAL: char = '\u{F532}';
    pub const ICON_FA7_HELICOPTER: char = '\u{F533}';
    pub const ICON_FA7_INFINITY: char = '\u{F534}';
    pub const ICON_FA7_KIWI_BIRD: char = '\u{F535}';
    pub const ICON_FA7_LESS_THAN_EQUAL: char = '\u{F537}';
    pub const ICON_FA7_MEMORY: char = '\u{F538}';
    pub const ICON_FA7_MICROPHONE_LINES_SLASH: char = '\u{F539}';
    pub const ICON_FA7_MONEY_BILL_WAVE: char = '\u{F53A}';
    pub const ICON_FA7_MONEY_BILL_1_WAVE: char = '\u{F53B}';
    pub const ICON_FA7_MONEY_CHECK: char = '\u{F53C}';
    pub const ICON_FA7_MONEY_CHECK_DOLLAR: char = '\u{F53D}';
    pub const ICON_FA7_NOT_EQUAL: char = '\u{F53E}';
    pub const ICON_FA7_PALETTE: char = '\u{F53F}';
    pub const ICON_FA7_SQUARE_PARKING: char = '\u{F540}';
    pub const ICON_FA7_DIAGRAM_PROJECT: char = '\u{F542}';
    pub const ICON_FA7_RECEIPT: char = '\u{F543}';
    pub const ICON_FA7_ROBOT: char = '\u{F544}';
    pub const ICON_FA7_RULER: char = '\u{F545}';
    pub const ICON_FA7_RULER_COMBINED: char = '\u{F546}';
    pub const ICON_FA7_RULER_HORIZONTAL: char = '\u{F547}';
    pub const ICON_FA7_RULER_VERTICAL: char = '\u{F548}';
    pub const ICON_FA7_SCHOOL: char = '\u{F549}';
    pub const ICON_FA7_SCREWDRIVER: char = '\u{F54A}';
    pub const ICON_FA7_SHOE_PRINTS: char = '\u{F54B}';
    pub const ICON_FA7_SKULL: char = '\u{F54C}';
    pub const ICON_FA7_BAN_SMOKING: char = '\u{F54D}';
    pub const ICON_FA7_STORE: char = '\u{F54E}';
    pub const ICON_FA7_SHOP: char = '\u{F54F}';
    pub const ICON_FA7_BARS_STAGGERED: char = '\u{F550}';
    pub const ICON_FA7_STROOPWAFEL: char = '\u{F551}';
    pub const ICON_FA7_TOOLBOX: char = '\u{F552}';
    pub const ICON_FA7_SHIRT: char = '\u{F553}';
    pub const ICON_FA7_PERSON_WALKING: char = '\u{F554}';
    pub const ICON_FA7_WALLET: char = '\u{F555}';
    pub const ICON_FA7_FACE_ANGRY: char = '\u{F556}';
    pub const ICON_FA7_ARCHWAY: char = '\u{F557}';
    pub const ICON_FA7_BOOK_ATLAS: char = '\u{F558}';
    pub const ICON_FA7_AWARD: char = '\u{F559}';
    pub const ICON_FA7_DELETE_LEFT: char = '\u{F55A}';
    pub const ICON_FA7_BEZIER_CURVE: char = '\u{F55B}';
    pub const ICON_FA7_BONG: char = '\u{F55C}';
    pub const ICON_FA7_BRUSH: char = '\u{F55D}';
    pub const ICON_FA7_BUS_SIMPLE: char = '\u{F55E}';
    pub const ICON_FA7_CANNABIS: char = '\u{F55F}';
    pub const ICON_FA7_CHECK_DOUBLE: char = '\u{F560}';
    pub const ICON_FA7_MARTINI_GLASS_CITRUS: char = '\u{F561}';
    pub const ICON_FA7_BELL_CONCIERGE: char = '\u{F562}';
    pub const ICON_FA7_COOKIE: char = '\u{F563}';
    pub const ICON_FA7_COOKIE_BITE: char = '\u{F564}';
    pub const ICON_FA7_CROP_SIMPLE: char = '\u{F565}';
    pub const ICON_FA7_TACHOGRAPH_DIGITAL: char = '\u{F566}';
    pub const ICON_FA7_FACE_DIZZY: char = '\u{F567}';
    pub const ICON_FA7_COMPASS_DRAFTING: char = '\u{F568}';
    pub const ICON_FA7_DRUM: char = '\u{F569}';
    pub const ICON_FA7_DRUM_STEELPAN: char = '\u{F56A}';
    pub const ICON_FA7_FEATHER_POINTED: char = '\u{F56B}';
    pub const ICON_FA7_FILE_CONTRACT: char = '\u{F56C}';
    pub const ICON_FA7_FILE_ARROW_DOWN: char = '\u{F56D}';
    pub const ICON_FA7_FILE_EXPORT: char = '\u{F56E}';
    pub const ICON_FA7_FILE_IMPORT: char = '\u{F56F}';
    pub const ICON_FA7_FILE_INVOICE: char = '\u{F570}';
    pub const ICON_FA7_FILE_INVOICE_DOLLAR: char = '\u{F571}';
    pub const ICON_FA7_FILE_PRESCRIPTION: char = '\u{F572}';
    pub const ICON_FA7_FILE_SIGNATURE: char = '\u{F573}';
    pub const ICON_FA7_FILE_ARROW_UP: char = '\u{F574}';
    pub const ICON_FA7_FILL: char = '\u{F575}';
    pub const ICON_FA7_FILL_DRIP: char = '\u{F576}';
    pub const ICON_FA7_FINGERPRINT: char = '\u{F577}';
    pub const ICON_FA7_FISH: char = '\u{F578}';
    pub const ICON_FA7_FACE_FLUSHED: char = '\u{F579}';
    pub const ICON_FA7_FACE_FROWN_OPEN: char = '\u{F57A}';
    pub const ICON_FA7_MARTINI_GLASS: char = '\u{F57B}';
    pub const ICON_FA7_EARTH_AFRICA: char = '\u{F57C}';
    pub const ICON_FA7_EARTH_AMERICAS: char = '\u{F57D}';
    pub const ICON_FA7_EARTH_ASIA: char = '\u{F57E}';
    pub const ICON_FA7_FACE_GRIMACE: char = '\u{F57F}';
    pub const ICON_FA7_FACE_GRIN: char = '\u{F580}';
    pub const ICON_FA7_FACE_GRIN_WIDE: char = '\u{F581}';
    pub const ICON_FA7_FACE_GRIN_BEAM: char = '\u{F582}';
    pub const ICON_FA7_FACE_GRIN_BEAM_SWEAT: char = '\u{F583}';
    pub const ICON_FA7_FACE_GRIN_HEARTS: char = '\u{F584}';
    pub const ICON_FA7_FACE_GRIN_SQUINT: char = '\u{F585}';
    pub const ICON_FA7_FACE_GRIN_SQUINT_TEARS: char = '\u{F586}';
    pub const ICON_FA7_FACE_GRIN_STARS: char = '\u{F587}';
    pub const ICON_FA7_FACE_GRIN_TEARS: char = '\u{F588}';
    pub const ICON_FA7_FACE_GRIN_TONGUE: char = '\u{F589}';
    pub const ICON_FA7_FACE_GRIN_TONGUE_SQUINT: char = '\u{F58A}';
    pub const ICON_FA7_FACE_GRIN_TONGUE_WINK: char = '\u{F58B}';
    pub const ICON_FA7_FACE_GRIN_WINK: char = '\u{F58C}';
    pub const ICON_FA7_GRIP: char = '\u{F58D}';
    pub const ICON_FA7_GRIP_VERTICAL: char = '\u{F58E}';
    pub const ICON_FA7_HEADSET: char = '\u{F590}';
    pub const ICON_FA7_HIGHLIGHTER: char = '\u{F591}';
    pub const ICON_FA7_HOT_TUB_PERSON: char = '\u{F593}';
    pub const ICON_FA7_HOTEL: char = '\u{F594}';
    pub const ICON_FA7_JOINT: char = '\u{F595}';
    pub const ICON_FA7_FACE_KISS: char = '\u{F596}';
    pub const ICON_FA7_FACE_KISS_BEAM: char = '\u{F597}';
    pub const ICON_FA7_FACE_KISS_WINK_HEART: char = '\u{F598}';
    pub const ICON_FA7_FACE_LAUGH: char = '\u{F599}';
    pub const ICON_FA7_FACE_LAUGH_BEAM: char = '\u{F59A}';
    pub const ICON_FA7_FACE_LAUGH_SQUINT: char = '\u{F59B}';
    pub const ICON_FA7_FACE_LAUGH_WINK: char = '\u{F59C}';
    pub const ICON_FA7_CART_FLATBED_SUITCASE: char = '\u{F59D}';
    pub const ICON_FA7_MAP_LOCATION: char = '\u{F59F}';
    pub const ICON_FA7_MAP_LOCATION_DOT: char = '\u{F5A0}';
    pub const ICON_FA7_MARKER: char = '\u{F5A1}';
    pub const ICON_FA7_MEDAL: char = '\u{F5A2}';
    pub const ICON_FA7_FACE_MEH_BLANK: char = '\u{F5A4}';
    pub const ICON_FA7_FACE_ROLLING_EYES: char = '\u{F5A5}';
    pub const ICON_FA7_MONUMENT: char = '\u{F5A6}';
    pub const ICON_FA7_MORTAR_PESTLE: char = '\u{F5A7}';
    pub const ICON_FA7_PAINT_ROLLER: char = '\u{F5AA}';
    pub const ICON_FA7_PASSPORT: char = '\u{F5AB}';
    pub const ICON_FA7_PEN_FANCY: char = '\u{F5AC}';
    pub const ICON_FA7_PEN_NIB: char = '\u{F5AD}';
    pub const ICON_FA7_PEN_RULER: char = '\u{F5AE}';
    pub const ICON_FA7_PLANE_ARRIVAL: char = '\u{F5AF}';
    pub const ICON_FA7_PLANE_DEPARTURE: char = '\u{F5B0}';
    pub const ICON_FA7_PRESCRIPTION: char = '\u{F5B1}';
    pub const ICON_FA7_FACE_SAD_CRY: char = '\u{F5B3}';
    pub const ICON_FA7_FACE_SAD_TEAR: char = '\u{F5B4}';
    pub const ICON_FA7_VAN_SHUTTLE: char = '\u{F5B6}';
    pub const ICON_FA7_SIGNATURE: char = '\u{F5B7}';
    pub const ICON_FA7_FACE_SMILE_BEAM: char = '\u{F5B8}';
    pub const ICON_FA7_SOLAR_PANEL: char = '\u{F5BA}';
    pub const ICON_FA7_SPA: char = '\u{F5BB}';
    pub const ICON_FA7_SPLOTCH: char = '\u{F5BC}';
    pub const ICON_FA7_SPRAY_CAN: char = '\u{F5BD}';
    pub const ICON_FA7_STAMP: char = '\u{F5BF}';
    pub const ICON_FA7_STAR_HALF_STROKE: char = '\u{F5C0}';
    pub const ICON_FA7_SUITCASE_ROLLING: char = '\u{F5C1}';
    pub const ICON_FA7_FACE_SURPRISE: char = '\u{F5C2}';
    pub const ICON_FA7_SWATCHBOOK: char = '\u{F5C3}';
    pub const ICON_FA7_PERSON_SWIMMING: char = '\u{F5C4}';
    pub const ICON_FA7_WATER_LADDER: char = '\u{F5C5}';
    pub const ICON_FA7_DROPLET_SLASH: char = '\u{F5C7}';
    pub const ICON_FA7_FACE_TIRED: char = '\u{F5C8}';
    pub const ICON_FA7_TOOTH: char = '\u{F5C9}';
    pub const ICON_FA7_UMBRELLA_BEACH: char = '\u{F5CA}';
    pub const ICON_FA7_WEIGHT_HANGING: char = '\u{F5CD}';
    pub const ICON_FA7_WINE_GLASS_EMPTY: char = '\u{F5CE}';
    pub const ICON_FA7_SPRAY_CAN_SPARKLES: char = '\u{F5D0}';
    pub const ICON_FA7_APPLE_WHOLE: char = '\u{F5D1}';
    pub const ICON_FA7_ATOM: char = '\u{F5D2}';
    pub const ICON_FA7_BONE: char = '\u{F5D7}';
    pub const ICON_FA7_BOOK_OPEN_READER: char = '\u{F5DA}';
    pub const ICON_FA7_BRAIN: char = '\u{F5DC}';
    pub const ICON_FA7_CAR_REAR: char = '\u{F5DE}';
    pub const ICON_FA7_CAR_BATTERY: char = '\u{F5DF}';
    pub const ICON_FA7_CAR_BURST: char = '\u{F5E1}';
    pub const ICON_FA7_CAR_SIDE: char = '\u{F5E4}';
    pub const ICON_FA7_CHARGING_STATION: char = '\u{F5E7}';
    pub const ICON_FA7_DIAMOND_TURN_RIGHT: char = '\u{F5EB}';
    pub const ICON_FA7_DRAW_POLYGON: char = '\u{F5EE}';
    pub const ICON_FA7_LAPTOP_CODE: char = '\u{F5FC}';
    pub const ICON_FA7_LAYER_GROUP: char = '\u{F5FD}';
    pub const ICON_FA7_LOCATION_CROSSHAIRS: char = '\u{F601}';
    pub const ICON_FA7_LUNGS: char = '\u{F604}';
    pub const ICON_FA7_MICROSCOPE: char = '\u{F610}';
    pub const ICON_FA7_OIL_CAN: char = '\u{F613}';
    pub const ICON_FA7_POOP: char = '\u{F619}';
    pub const ICON_FA7_SHAPES: char = '\u{F61F}';
    pub const ICON_FA7_STAR_OF_LIFE: char = '\u{F621}';
    pub const ICON_FA7_GAUGE: char = '\u{F624}';
    pub const ICON_FA7_GAUGE_HIGH: char = '\u{F625}';
    pub const ICON_FA7_GAUGE_SIMPLE: char = '\u{F629}';
    pub const ICON_FA7_GAUGE_SIMPLE_HIGH: char = '\u{F62A}';
    pub const ICON_FA7_TEETH: char = '\u{F62E}';
    pub const ICON_FA7_TEETH_OPEN: char = '\u{F62F}';
    pub const ICON_FA7_MASKS_THEATER: char = '\u{F630}';
    pub const ICON_FA7_TRAFFIC_LIGHT: char = '\u{F637}';
    pub const ICON_FA7_TRUCK_MONSTER: char = '\u{F63B}';
    pub const ICON_FA7_TRUCK_PICKUP: char = '\u{F63C}';
    pub const ICON_FA7_RECTANGLE_AD: char = '\u{F641}';
    pub const ICON_FA7_ANKH: char = '\u{F644}';
    pub const ICON_FA7_BOOK_BIBLE: char = '\u{F647}';
    pub const ICON_FA7_BUSINESS_TIME: char = '\u{F64A}';
    pub const ICON_FA7_CITY: char = '\u{F64F}';
    pub const ICON_FA7_COMMENT_DOLLAR: char = '\u{F651}';
    pub const ICON_FA7_COMMENTS_DOLLAR: char = '\u{F653}';
    pub const ICON_FA7_CROSS: char = '\u{F654}';
    pub const ICON_FA7_DHARMACHAKRA: char = '\u{F655}';
    pub const ICON_FA7_ENVELOPE_OPEN_TEXT: char = '\u{F658}';
    pub const ICON_FA7_FOLDER_MINUS: char = '\u{F65D}';
    pub const ICON_FA7_FOLDER_PLUS: char = '\u{F65E}';
    pub const ICON_FA7_FILTER_CIRCLE_DOLLAR: char = '\u{F662}';
    pub const ICON_FA7_GOPURAM: char = '\u{F664}';
    pub const ICON_FA7_HAMSA: char = '\u{F665}';
    pub const ICON_FA7_BAHAI: char = '\u{F666}';
    pub const ICON_FA7_JEDI: char = '\u{F669}';
    pub const ICON_FA7_BOOK_JOURNAL_WHILLS: char = '\u{F66A}';
    pub const ICON_FA7_KAABA: char = '\u{F66B}';
    pub const ICON_FA7_KHANDA: char = '\u{F66D}';
    pub const ICON_FA7_LANDMARK: char = '\u{F66F}';
    pub const ICON_FA7_ENVELOPES_BULK: char = '\u{F674}';
    pub const ICON_FA7_MENORAH: char = '\u{F676}';
    pub const ICON_FA7_MOSQUE: char = '\u{F678}';
    pub const ICON_FA7_OM: char = '\u{F679}';
    pub const ICON_FA7_SPAGHETTI_MONSTER_FLYING: char = '\u{F67B}';
    pub const ICON_FA7_PEACE: char = '\u{F67C}';
    pub const ICON_FA7_PLACE_OF_WORSHIP: char = '\u{F67F}';
    pub const ICON_FA7_SQUARE_POLL_VERTICAL: char = '\u{F681}';
    pub const ICON_FA7_SQUARE_POLL_HORIZONTAL: char = '\u{F682}';
    pub const ICON_FA7_PERSON_PRAYING: char = '\u{F683}';
    pub const ICON_FA7_HANDS_PRAYING: char = '\u{F684}';
    pub const ICON_FA7_BOOK_QURAN: char = '\u{F687}';
    pub const ICON_FA7_MAGNIFYING_GLASS_DOLLAR: char = '\u{F688}';
    pub const ICON_FA7_MAGNIFYING_GLASS_LOCATION: char = '\u{F689}';
    pub const ICON_FA7_SOCKS: char = '\u{F696}';
    pub const ICON_FA7_SQUARE_ROOT_VARIABLE: char = '\u{F698}';
    pub const ICON_FA7_STAR_AND_CRESCENT: char = '\u{F699}';
    pub const ICON_FA7_STAR_OF_DAVID: char = '\u{F69A}';
    pub const ICON_FA7_SYNAGOGUE: char = '\u{F69B}';
    pub const ICON_FA7_SCROLL_TORAH: char = '\u{F6A0}';
    pub const ICON_FA7_TORII_GATE: char = '\u{F6A1}';
    pub const ICON_FA7_VIHARA: char = '\u{F6A7}';
    pub const ICON_FA7_VOLUME: char = '\u{F6A8}';
    pub const ICON_FA7_VOLUME_XMARK: char = '\u{F6A9}';
    pub const ICON_FA7_YIN_YANG: char = '\u{F6AD}';
    pub const ICON_FA7_BLENDER_PHONE: char = '\u{F6B6}';
    pub const ICON_FA7_BOOK_SKULL: char = '\u{F6B7}';
    pub const ICON_FA7_CAMPGROUND: char = '\u{F6BB}';
    pub const ICON_FA7_CAT: char = '\u{F6BE}';
    pub const ICON_FA7_CHAIR: char = '\u{F6C0}';
    pub const ICON_FA7_CLOUD_MOON: char = '\u{F6C3}';
    pub const ICON_FA7_CLOUD_SUN: char = '\u{F6C4}';
    pub const ICON_FA7_COW: char = '\u{F6C8}';
    pub const ICON_FA7_DICE_D20: char = '\u{F6CF}';
    pub const ICON_FA7_DICE_D6: char = '\u{F6D1}';
    pub const ICON_FA7_DOG: char = '\u{F6D3}';
    pub const ICON_FA7_DRAGON: char = '\u{F6D5}';
    pub const ICON_FA7_DRUMSTICK_BITE: char = '\u{F6D7}';
    pub const ICON_FA7_DUNGEON: char = '\u{F6D9}';
    pub const ICON_FA7_FILE_CSV: char = '\u{F6DD}';
    pub const ICON_FA7_HAND_FIST: char = '\u{F6DE}';
    pub const ICON_FA7_GHOST: char = '\u{F6E2}';
    pub const ICON_FA7_HAMMER: char = '\u{F6E3}';
    pub const ICON_FA7_HANUKIAH: char = '\u{F6E6}';
    pub const ICON_FA7_HAT_WIZARD: char = '\u{F6E8}';
    pub const ICON_FA7_PERSON_HIKING: char = '\u{F6EC}';
    pub const ICON_FA7_HIPPO: char = '\u{F6ED}';
    pub const ICON_FA7_HORSE: char = '\u{F6F0}';
    pub const ICON_FA7_HOUSE_CHIMNEY_CRACK: char = '\u{F6F1}';
    pub const ICON_FA7_HRYVNIA_SIGN: char = '\u{F6F2}';
    pub const ICON_FA7_MASK: char = '\u{F6FA}';
    pub const ICON_FA7_MOUNTAIN: char = '\u{F6FC}';
    pub const ICON_FA7_NETWORK_WIRED: char = '\u{F6FF}';
    pub const ICON_FA7_OTTER: char = '\u{F700}';
    pub const ICON_FA7_RING: char = '\u{F70B}';
    pub const ICON_FA7_PERSON_RUNNING: char = '\u{F70C}';
    pub const ICON_FA7_SCROLL: char = '\u{F70E}';
    pub const ICON_FA7_SKULL_CROSSBONES: char = '\u{F714}';
    pub const ICON_FA7_SLASH: char = '\u{F715}';
    pub const ICON_FA7_SPIDER: char = '\u{F717}';
    pub const ICON_FA7_TOILET_PAPER: char = '\u{F71E}';
    pub const ICON_FA7_TRACTOR: char = '\u{F722}';
    pub const ICON_FA7_USER_INJURED: char = '\u{F728}';
    pub const ICON_FA7_VR_CARDBOARD: char = '\u{F729}';
    pub const ICON_FA7_WAND_SPARKLES: char = '\u{F72B}';
    pub const ICON_FA7_WIND: char = '\u{F72E}';
    pub const ICON_FA7_WINE_BOTTLE: char = '\u{F72F}';
    pub const ICON_FA7_CLOUD_MEATBALL: char = '\u{F73B}';
    pub const ICON_FA7_CLOUD_MOON_RAIN: char = '\u{F73C}';
    pub const ICON_FA7_CLOUD_RAIN: char = '\u{F73D}';
    pub const ICON_FA7_CLOUD_SHOWERS_HEAVY: char = '\u{F740}';
    pub const ICON_FA7_CLOUD_SUN_RAIN: char = '\u{F743}';
    pub const ICON_FA7_DEMOCRAT: char = '\u{F747}';
    pub const ICON_FA7_FLAG_USA: char = '\u{F74D}';
    pub const ICON_FA7_HURRICANE: char = '\u{F751}';
    pub const ICON_FA7_LANDMARK_DOME: char = '\u{F752}';
    pub const ICON_FA7_METEOR: char = '\u{F753}';
    pub const ICON_FA7_PERSON_BOOTH: char = '\u{F756}';
    pub const ICON_FA7_POO_STORM: char = '\u{F75A}';
    pub const ICON_FA7_RAINBOW: char = '\u{F75B}';
    pub const ICON_FA7_REPUBLICAN: char = '\u{F75E}';
    pub const ICON_FA7_SMOG: char = '\u{F75F}';
    pub const ICON_FA7_TEMPERATURE_HIGH: char = '\u{F769}';
    pub const ICON_FA7_TEMPERATURE_LOW: char = '\u{F76B}';
    pub const ICON_FA7_CLOUD_BOLT: char = '\u{F76C}';
    pub const ICON_FA7_TORNADO: char = '\u{F76F}';
    pub const ICON_FA7_VOLCANO: char = '\u{F770}';
    pub const ICON_FA7_CHECK_TO_SLOT: char = '\u{F772}';
    pub const ICON_FA7_WATER: char = '\u{F773}';
    pub const ICON_FA7_BABY: char = '\u{F77C}';
    pub const ICON_FA7_BABY_CARRIAGE: char = '\u{F77D}';
    pub const ICON_FA7_BIOHAZARD: char = '\u{F780}';
    pub const ICON_FA7_BLOG: char = '\u{F781}';
    pub const ICON_FA7_CALENDAR_DAY: char = '\u{F783}';
    pub const ICON_FA7_CALENDAR_WEEK: char = '\u{F784}';
    pub const ICON_FA7_CANDY_CANE: char = '\u{F786}';
    pub const ICON_FA7_CARROT: char = '\u{F787}';
    pub const ICON_FA7_CASH_REGISTER: char = '\u{F788}';
    pub const ICON_FA7_MINIMIZE: char = '\u{F78C}';
    pub const ICON_FA7_DUMPSTER: char = '\u{F793}';
    pub const ICON_FA7_DUMPSTER_FIRE: char = '\u{F794}';
    pub const ICON_FA7_ETHERNET: char = '\u{F796}';
    pub const ICON_FA7_GIFTS: char = '\u{F79C}';
    pub const ICON_FA7_CHAMPAGNE_GLASSES: char = '\u{F79F}';
    pub const ICON_FA7_WHISKEY_GLASS: char = '\u{F7A0}';
    pub const ICON_FA7_EARTH_EUROPE: char = '\u{F7A2}';
    pub const ICON_FA7_GRIP_LINES: char = '\u{F7A4}';
    pub const ICON_FA7_GRIP_LINES_VERTICAL: char = '\u{F7A5}';
    pub const ICON_FA7_GUITAR: char = '\u{F7A6}';
    pub const ICON_FA7_HEART_CRACK: char = '\u{F7A9}';
    pub const ICON_FA7_HOLLY_BERRY: char = '\u{F7AA}';
    pub const ICON_FA7_HORSE_HEAD: char = '\u{F7AB}';
    pub const ICON_FA7_ICICLES: char = '\u{F7AD}';
    pub const ICON_FA7_IGLOO: char = '\u{F7AE}';
    pub const ICON_FA7_MITTEN: char = '\u{F7B5}';
    pub const ICON_FA7_MUG_HOT: char = '\u{F7B6}';
    pub const ICON_FA7_RADIATION: char = '\u{F7B9}';
    pub const ICON_FA7_CIRCLE_RADIATION: char = '\u{F7BA}';
    pub const ICON_FA7_RESTROOM: char = '\u{F7BD}';
    pub const ICON_FA7_SATELLITE: char = '\u{F7BF}';
    pub const ICON_FA7_SATELLITE_DISH: char = '\u{F7C0}';
    pub const ICON_FA7_SD_CARD: char = '\u{F7C2}';
    pub const ICON_FA7_SIM_CARD: char = '\u{F7C4}';
    pub const ICON_FA7_PERSON_SKATING: char = '\u{F7C5}';
    pub const ICON_FA7_PERSON_SKIING: char = '\u{F7C9}';
    pub const ICON_FA7_PERSON_SKIING_NORDIC: char = '\u{F7CA}';
    pub const ICON_FA7_SLEIGH: char = '\u{F7CC}';
    pub const ICON_FA7_COMMENT_SMS: char = '\u{F7CD}';
    pub const ICON_FA7_PERSON_SNOWBOARDING: char = '\u{F7CE}';
    pub const ICON_FA7_SNOWMAN: char = '\u{F7D0}';
    pub const ICON_FA7_SNOWPLOW: char = '\u{F7D2}';
    pub const ICON_FA7_TENGE_SIGN: char = '\u{F7D7}';
    pub const ICON_FA7_TOILET: char = '\u{F7D8}';
    pub const ICON_FA7_SCREWDRIVER_WRENCH: char = '\u{F7D9}';
    pub const ICON_FA7_CABLE_CAR: char = '\u{F7DA}';
    pub const ICON_FA7_FIRE_FLAME_CURVED: char = '\u{F7E4}';
    pub const ICON_FA7_BACON: char = '\u{F7E5}';
    pub const ICON_FA7_BOOK_MEDICAL: char = '\u{F7E6}';
    pub const ICON_FA7_BREAD_SLICE: char = '\u{F7EC}';
    pub const ICON_FA7_CHEESE: char = '\u{F7EF}';
    pub const ICON_FA7_HOUSE_CHIMNEY_MEDICAL: char = '\u{F7F2}';
    pub const ICON_FA7_CLIPBOARD_USER: char = '\u{F7F3}';
    pub const ICON_FA7_COMMENT_MEDICAL: char = '\u{F7F5}';
    pub const ICON_FA7_CRUTCH: char = '\u{F7F7}';
    pub const ICON_FA7_DISEASE: char = '\u{F7FA}';
    pub const ICON_FA7_EGG: char = '\u{F7FB}';
    pub const ICON_FA7_FOLDER_TREE: char = '\u{F802}';
    pub const ICON_FA7_BURGER: char = '\u{F805}';
    pub const ICON_FA7_HAND_MIDDLE_FINGER: char = '\u{F806}';
    pub const ICON_FA7_HELMET_SAFETY: char = '\u{F807}';
    pub const ICON_FA7_HOSPITAL_USER: char = '\u{F80D}';
    pub const ICON_FA7_HOTDOG: char = '\u{F80F}';
    pub const ICON_FA7_ICE_CREAM: char = '\u{F810}';
    pub const ICON_FA7_LAPTOP_MEDICAL: char = '\u{F812}';
    pub const ICON_FA7_PAGER: char = '\u{F815}';
    pub const ICON_FA7_PEPPER_HOT: char = '\u{F816}';
    pub const ICON_FA7_PIZZA_SLICE: char = '\u{F818}';
    pub const ICON_FA7_SACK_DOLLAR: char = '\u{F81D}';
    pub const ICON_FA7_BOOK_TANAKH: char = '\u{F827}';
    pub const ICON_FA7_BARS_PROGRESS: char = '\u{F828}';
    pub const ICON_FA7_TRASH_ARROW_UP: char = '\u{F829}';
    pub const ICON_FA7_TRASH_CAN_ARROW_UP: char = '\u{F82A}';
    pub const ICON_FA7_USER_NURSE: char = '\u{F82F}';
    pub const ICON_FA7_WAVE_SQUARE: char = '\u{F83E}';
    pub const ICON_FA7_PERSON_BIKING: char = '\u{F84A}';
    pub const ICON_FA7_BORDER_ALL: char = '\u{F84C}';
    pub const ICON_FA7_BORDER_NONE: char = '\u{F850}';
    pub const ICON_FA7_BORDER_TOP_LEFT: char = '\u{F853}';
    pub const ICON_FA7_PERSON_DIGGING: char = '\u{F85E}';
    pub const ICON_FA7_FAN: char = '\u{F863}';
    pub const ICON_FA7_ICONS: char = '\u{F86D}';
    pub const ICON_FA7_PHONE_FLIP: char = '\u{F879}';
    pub const ICON_FA7_SQUARE_PHONE_FLIP: char = '\u{F87B}';
    pub const ICON_FA7_PHOTO_FILM: char = '\u{F87C}';
    pub const ICON_FA7_TEXT_SLASH: char = '\u{F87D}';
    pub const ICON_FA7_ARROW_DOWN_Z_A: char = '\u{F881}';
    pub const ICON_FA7_ARROW_UP_Z_A: char = '\u{F882}';
    pub const ICON_FA7_ARROW_DOWN_SHORT_WIDE: char = '\u{F884}';
    pub const ICON_FA7_ARROW_UP_SHORT_WIDE: char = '\u{F885}';
    pub const ICON_FA7_ARROW_DOWN_9_1: char = '\u{F886}';
    pub const ICON_FA7_ARROW_UP_9_1: char = '\u{F887}';
    pub const ICON_FA7_SPELL_CHECK: char = '\u{F891}';
    pub const ICON_FA7_VOICEMAIL: char = '\u{F897}';
    pub const ICON_FA7_HAT_COWBOY: char = '\u{F8C0}';
    pub const ICON_FA7_HAT_COWBOY_SIDE: char = '\u{F8C1}';
    pub const ICON_FA7_COMPUTER_MOUSE: char = '\u{F8CC}';
    pub const ICON_FA7_RADIO: char = '\u{F8D7}';
    pub const ICON_FA7_RECORD_VINYL: char = '\u{F8D9}';
    pub const ICON_FA7_WALKIE_TALKIE: char = '\u{F8EF}';
    pub const ICON_FA7_CARAVAN: char = '\u{F8FF}';
}
