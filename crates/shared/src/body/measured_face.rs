//! A person's head as measured from MakeHuman's base person (CC0) by `cargo xtask
//! shapes`, which `cargo xtask test` checks these figures still match: how far its skin
//! is from the middle of the head, by direction. Every figure is in thousandths of the
//! head's half width, half height and half depth, so it fits a head of any size.

/// The turns measured, in degrees from straight ahead round to the back.
pub const FACE_TURNS: [i32; 12] = [0, 6, 13, 21, 31, 43, 60, 80, 100, 125, 152, 180];

/// How far up the rows are, in degrees, as they are at the front.
pub const FACE_RISES: [i32; 19] = [
    80, 63, 46, 30, 17, 8, 1, -5, -11, -17, -21, -24, -28, -31, -35, -39, -45, -53, -62,
];

/// How far down the lowest row is at each turn: under the chin in front, along the jaw,
/// at the nape behind. The rows below level are nearer together where it is higher.
pub const FACE_LOWEST: [i32; 12] = [62, 62, 62, 62, 61, 59, 55, 50, 45, 40, 34, 31];

/// How far out the skin is, a row for each rise of a figure for each turn.
pub const PERSON_FACE: [[i32; 12]; 19] = [
    [
        1006, 1005, 1004, 1005, 1006, 1009, 1006, 1002, 1000, 999, 1002, 1007,
    ],
    [
        1020, 1017, 1018, 1022, 1027, 1033, 1040, 1052, 1043, 1060, 1033, 1029,
    ],
    [
        1042, 1039, 1039, 1041, 1048, 1069, 1085, 1089, 1087, 1103, 1088, 1062,
    ],
    [
        1044, 1043, 1046, 1045, 1048, 1060, 1076, 1090, 1099, 1108, 1111, 1068,
    ],
    [
        1038, 1034, 1035, 1033, 1034, 1042, 1033, 1034, 1057, 1070, 1091, 1040,
    ],
    [
        1006, 1001, 996, 996, 1013, 1027, 997, 981, 1013, 1030, 1053, 1011,
    ],
    [
        976, 960, 925, 934, 1003, 1026, 997, 964, 980, 1001, 1023, 995,
    ],
    [
        999, 952, 890, 924, 995, 1018, 1009, 963, 975, 991, 1007, 990,
    ],
    [
        1090, 1029, 959, 977, 1013, 1044, 1021, 970, 975, 981, 987, 976,
    ],
    [
        1210, 1170, 1018, 1025, 1052, 1072, 1034, 982, 979, 976, 972, 962,
    ],
    [
        1168, 1103, 1070, 1048, 1072, 1074, 1040, 987, 980, 971, 962, 955,
    ],
    [
        1132, 1107, 1073, 1068, 1085, 1088, 1042, 992, 982, 969, 955, 946,
    ],
    [
        1211, 1196, 1159, 1109, 1104, 1093, 1043, 995, 982, 966, 948, 933,
    ],
    [
        1195, 1185, 1170, 1133, 1118, 1093, 1047, 997, 983, 965, 945, 924,
    ],
    [
        1252, 1231, 1193, 1154, 1142, 1104, 1051, 989, 975, 958, 940, 913,
    ],
    [
        1237, 1224, 1211, 1192, 1161, 1115, 1057, 985, 972, 955, 937, 904,
    ],
    [
        1316, 1307, 1292, 1248, 1191, 1132, 1069, 974, 965, 953, 940, 892,
    ],
    [
        1253, 1244, 1228, 1201, 1169, 1128, 1052, 957, 955, 952, 949, 886,
    ],
    [
        1126, 1119, 1106, 1090, 1073, 1054, 1008, 950, 957, 966, 976, 891,
    ],
];
