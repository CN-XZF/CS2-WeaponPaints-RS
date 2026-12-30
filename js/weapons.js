const WEAPONS = [
  {
    weapon_defindex: 1,
    weapon_name: "weapon_deagle",
    paint: 0,
    image:
      "./assets/weapons/weapon_deagle.png",
    alias: "Desert Eagle",
    name: "沙漠之鹰",
  },
  {
    weapon_defindex: 2,
    weapon_name: "weapon_elite",
    paint: 0,
    image:
      "./assets/weapons/weapon_elite.png",
    alias: "Dual Berettas",
    name: "双持贝瑞塔",
  },
  {
    weapon_defindex: 3,
    weapon_name: "weapon_fiveseven",
    paint: 0,
    image:
      "./assets/weapons/weapon_fiveseven.png",
    alias: "Five-SeveN",
    name: "FN57",
  },
  {
    weapon_defindex: 4,
    weapon_name: "weapon_glock",
    paint: 0,
    image:
      "./assets/weapons/weapon_glock.png",
    alias: "Glock-18",
    name: "格洛克18型",
  },
  {
    weapon_defindex: 7,
    weapon_name: "weapon_ak47",
    paint: 0,
    image:
      "./assets/weapons/weapon_ak47.png",
    alias: "AK-47",
    name: "AK-47",
  },
  {
    weapon_defindex: 8,
    weapon_name: "weapon_aug",
    paint: 0,
    image:
      "./assets/weapons/weapon_aug.png",
    alias: "AUG",
    name: "AUG",
  },
  {
    weapon_defindex: 9,
    weapon_name: "weapon_awp",
    paint: 0,
    image:
      "./assets/weapons/weapon_awp.png",
    alias: "AWP",
    name: "AWP",
  },
  {
    weapon_defindex: 10,
    weapon_name: "weapon_famas",
    paint: 0,
    image:
      "./assets/weapons/weapon_famas.png",
    alias: "FAMAS",
    name: "法玛斯",
  },
  {
    weapon_defindex: 11,
    weapon_name: "weapon_g3sg1",
    paint: 0,
    image:
      "./assets/weapons/weapon_g3sg1.png",
    alias: "G3SG1",
    name: "G3SG1",
  },
  {
    weapon_defindex: 13,
    weapon_name: "weapon_galilar",
    paint: 0,
    image:
      "./assets/weapons/weapon_galilar.png",
    alias: "Galil AR",
    name: "加利尔AR",
  },
  {
    weapon_defindex: 14,
    weapon_name: "weapon_m249",
    paint: 0,
    image:
      "./assets/weapons/weapon_m249.png",
    alias: "M249",
    name: "M249",
  },
  {
    weapon_defindex: 16,
    weapon_name: "weapon_m4a1",
    paint: 0,
    image:
      "./assets/weapons/weapon_m4a1.png",
    alias: "M4A4",
    name: "M4A4",
  },
  {
    weapon_defindex: 17,
    weapon_name: "weapon_mac10",
    paint: 0,
    image:
      "./assets/weapons/weapon_mac10.png",
    alias: "MAC-10",
    name: "MAC-10",
  },
  {
    weapon_defindex: 19,
    weapon_name: "weapon_p90",
    paint: 0,
    image:
      "./assets/weapons/weapon_p90.png",
    alias: "P90",
    name: "P90",
  },
  {
    weapon_defindex: 23,
    weapon_name: "weapon_mp5sd",
    paint: 0,
    image:
      "./assets/weapons/weapon_mp5sd.png",
    alias: "MP5-SD",
    name: "MP5-SD",
  },
  {
    weapon_defindex: 24,
    weapon_name: "weapon_ump45",
    paint: 0,
    image:
      "./assets/weapons/weapon_ump45.png",
    alias: "UMP-45",
    name: "UMP-45",
  },
  {
    weapon_defindex: 25,
    weapon_name: "weapon_xm1014",
    paint: 0,
    image:
      "./assets/weapons/weapon_xm1014.png",
    alias: "XM1014",
    name: "XM1014",
  },
  {
    weapon_defindex: 26,
    weapon_name: "weapon_bizon",
    paint: 0,
    image:
      "./assets/weapons/weapon_bizon.png",
    alias: "PP-Bizon",
    name: "PP-野牛",
  },
  {
    weapon_defindex: 27,
    weapon_name: "weapon_mag7",
    paint: 0,
    image:
      "./assets/weapons/weapon_mag7.png",
    alias: "MAG-7",
    name: "MAG-7",
  },
  {
    weapon_defindex: 28,
    weapon_name: "weapon_negev",
    paint: 0,
    image:
      "./assets/weapons/weapon_negev.png",
    alias: "Negev",
    name: "内格夫",
  },
  {
    weapon_defindex: 29,
    weapon_name: "weapon_sawedoff",
    paint: 0,
    image:
      "./assets/weapons/weapon_sawedoff.png",
    alias: "Sawed-Off",
    name: "截短霰弹枪",
  },
  {
    weapon_defindex: 30,
    weapon_name: "weapon_tec9",
    paint: 0,
    image:
      "./assets/weapons/weapon_tec9.png",
    alias: "Tec-9",
    name: "Tec-9",
  },
  {
    weapon_defindex: 31,
    weapon_name: "weapon_taser",
    paint: 0,
    image:
      "./assets/weapons/weapon_taser.png",
    alias: "Zeus x27",
    name: "宙斯x27电击枪",
  },
  {
    weapon_defindex: 32,
    weapon_name: "weapon_hkp2000",
    paint: 0,
    image:
      "./assets/weapons/weapon_hkp2000.png",
    alias: "P2000",
    name: "P2000",
  },
  {
    weapon_defindex: 33,
    weapon_name: "weapon_mp7",
    paint: 0,
    image:
      "./assets/weapons/weapon_mp7.png",
    alias: "MP7",
    name: "MP7",
  },
  {
    weapon_defindex: 34,
    weapon_name: "weapon_mp9",
    paint: 0,
    image:
      "./assets/weapons/weapon_mp9.png",
    alias: "MP9",
    name: "MP9",
  },
  {
    weapon_defindex: 35,
    weapon_name: "weapon_nova",
    paint: 0,
    image:
      "./assets/weapons/weapon_nova.png",
    alias: "Nova",
    name: "新星",
  },
  {
    weapon_defindex: 36,
    weapon_name: "weapon_p250",
    paint: 0,
    image:
      "./assets/weapons/weapon_p250.png",
    alias: "P250",
    name: "P250",
  },
  {
    weapon_defindex: 38,
    weapon_name: "weapon_scar20",
    paint: 0,
    image:
      "./assets/weapons/weapon_scar20.png",
    alias: "SCAR-20",
    name: "SCAR-20",
  },
  {
    weapon_defindex: 39,
    weapon_name: "weapon_sg556",
    paint: 0,
    image:
      "./assets/weapons/weapon_sg556.png",
    alias: "SG 553",
    name: "SG 553",
  },
  {
    weapon_defindex: 40,
    weapon_name: "weapon_ssg08",
    paint: 0,
    image:
      "./assets/weapons/weapon_ssg08.png",
    alias: "SSG 08",
    name: "SSG 08",
  },
  {
    weapon_defindex: 60,
    weapon_name: "weapon_m4a1_silencer",
    paint: 0,
    image:
      "./assets/weapons/weapon_m4a1_silencer.png",
    alias: "M4A1-S",
    name: "M4A1消音版",
  },
  {
    weapon_defindex: 61,
    weapon_name: "weapon_usp_silencer",
    paint: 0,
    image:
      "./assets/weapons/weapon_usp_silencer.png",
    alias: "USP-S",
    name: "USP消音版",
  },
  {
    weapon_defindex: 63,
    weapon_name: "weapon_cz75a",
    paint: 0,
    image:
      "./assets/weapons/weapon_cz75a.png",
    alias: "CZ75-Auto",
    name: "CZ75自动型",
  },
  {
    weapon_defindex: 64,
    weapon_name: "weapon_revolver",
    paint: 0,
    image:
      "./assets/weapons/weapon_revolver.png",
    alias: "R8 Revolver",
    name: "R8左轮手枪",
  }
]

const KNIVES = [
  {
    weapon_defindex: 500,
    weapon_name: "weapon_bayonet",
    paint: 0,
    image:
      "./assets/weapons/weapon_bayonet.png",
    alias: "Bayonet",
    name: "刺刀",
  },
  {
    weapon_defindex: 503,
    weapon_name: "weapon_knife_css",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_css.png",
    alias: "Classic Knife",
    name: "海豹短刀",
  },
  {
    weapon_defindex: 505,
    weapon_name: "weapon_knife_flip",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_flip.png",
    alias: "Flip Knife",
    name: "折叠刀",
  },
  {
    weapon_defindex: 506,
    weapon_name: "weapon_knife_gut",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_gut.png",
    alias: "Gut Knife",
    name: "穿肠刀",
  },
  {
    weapon_defindex: 507,
    weapon_name: "weapon_knife_karambit",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_karambit.png",
    alias: "Karambit",
    name: "爪子刀",
  },
  {
    weapon_defindex: 508,
    weapon_name: "weapon_knife_m9_bayonet",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_m9_bayonet.png",
    alias: "M9 Bayonet",
    name: "M9 刺刀",
  },
  {
    weapon_defindex: 509,
    weapon_name: "weapon_knife_tactical",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_tactical.png",
    alias: "Huntsman Knife",
    name: "猎杀者匕首",
  },
  {
    weapon_defindex: 512,
    weapon_name: "weapon_knife_falchion",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_falchion.png",
    alias: "Falchion Knife",
    name: "弯刀",
  },
  {
    weapon_defindex: 514,
    weapon_name: "weapon_knife_survival_bowie",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_survival_bowie.png",
    alias: "Bowie Knife",
    name: "鲍伊猎刀",
  },
  {
    weapon_defindex: 515,
    weapon_name: "weapon_knife_butterfly",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_butterfly.png",
    alias: "Butterfly Knife",
    name: "蝴蝶刀",
  },
  {
    weapon_defindex: 516,
    weapon_name: "weapon_knife_push",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_push.png",
    alias: "Shadow Daggers",
    name: "暗影双匕",
  },
  {
    weapon_defindex: 517,
    weapon_name: "weapon_knife_cord",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_cord.png",
    alias: "Paracord Knife",
    name: "系绳匕首",
  },
  {
    weapon_defindex: 518,
    weapon_name: "weapon_knife_canis",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_canis.png",
    alias: "Survival Knife",
    name: "求生匕首",
  },
  {
    weapon_defindex: 519,
    weapon_name: "weapon_knife_ursus",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_ursus.png",
    alias: "Ursus Knife",
    name: "熊刀",
  },
  {
    weapon_defindex: 520,
    weapon_name: "weapon_knife_gypsy_jackknife",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_gypsy_jackknife.png",
    alias: "Navaja Knife",
    name: "折刀",
  },
  {
    weapon_defindex: 521,
    weapon_name: "weapon_knife_outdoor",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_outdoor.png",
    alias: "Nomad Knife",
    name: "流浪者匕首",
  },
  {
    weapon_defindex: 522,
    weapon_name: "weapon_knife_stiletto",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_stiletto.png",
    alias: "Stiletto Knife",
    name: "短剑",
  },
  {
    weapon_defindex: 523,
    weapon_name: "weapon_knife_widowmaker",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_widowmaker.png",
    alias: "Talon Knife",
    name: "锯齿爪刀",
  },
  {
    weapon_defindex: 525,
    weapon_name: "weapon_knife_skeleton",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_skeleton.png",
    alias: "Skeleton Knife",
    name: "骷髅匕首",
  },
  {
    weapon_defindex: 526,
    weapon_name: "weapon_knife_kukri",
    paint: 0,
    image:
      "./assets/weapons/weapon_knife_kukri.png",
    alias: "Kukri Knife",
    name: "廓尔喀刀",
  },
]

const DEFINDEXES = {
  weapon_deagle: 1,
  weapon_elite: 2,
  weapon_fiveseven: 3,
  weapon_glock: 4,
  weapon_ak47: 7,
  weapon_aug: 8,
  weapon_awp: 9,
  weapon_famas: 10,
  weapon_g3sg1: 11,
  weapon_galil: 13,
  weapon_m249: 14,
  weapon_m4a1: 16,
  weapon_mac10: 17,
  weapon_p90: 19,
  weapon_mp5sd: 23,
  weapon_ump45: 24,
  weapon_xm1014: 25,
  weapon_bizon: 26,
  weapon_mag7: 27,
  weapon_negev: 28,
  weapon_sawedoff: 29,
  weapon_tec9: 30,
  weapon_taser: 31,
  weapon_hkp2000: 32,
  weapon_mp7: 33,
  weapon_mp9: 34,
  weapon_nova: 35,
  weapon_p250: 36,
  weapon_shield: 37,
  weapon_scar20: 38,
  weapon_sg556: 39,
  weapon_ssg08: 40,
  weapon_knifegg: 41,
  weapon_knife: 42,
  weapon_flashbang: 43,
  weapon_hegrenade: 44,
  weapon_smokegrenade: 45,
  weapon_molotov: 46,
  weapon_decoy: 47,
  weapon_incgrenade: 48,
  weapon_c4: 49,
  weapon_healthshot: 57,
  weapon_knife_t: 59,
  weapon_m4a1_silencer: 60,
  weapon_usp_silencer: 61,
  weapon_cz75a: 63,
  weapon_revolver: 64,
  weapon_tagrenade: 68,
  weapon_fists: 69,
  weapon_breachcharge: 70,
  weapon_tablet: 72,
  weapon_melee: 74,
  weapon_axe: 75,
  weapon_hammer: 76,
  weapon_spanner: 78,
  weapon_knife_ghost: 80,
  weapon_firebomb: 81,
  weapon_diversion: 82,
  weapon_frag_grenade: 83,
  weapon_snowball: 84,
  weapon_bumpmine: 85,
  weapon_bayonet: 500,
  weapon_knife_css: 503,
  weapon_knife_flip: 505,
  weapon_knife_gut: 506,
  weapon_knife_karambit: 507,
  weapon_knife_m9_bayonet: 508,
  weapon_knife_tactical: 509,
  weapon_knife_falchion: 512,
  weapon_knife_survival_bowie: 514,
  weapon_knife_butterfly: 515,
  weapon_knife_push: 516,
  weapon_knife_cord: 517,
  weapon_knife_canis: 518,
  weapon_knife_ursus: 519,
  weapon_knife_gypsy_jackknife: 520,
  weapon_knife_outdoor: 521,
  weapon_knife_stiletto: 522,
  weapon_knife_widowmaker: 523,
  weapon_knife_skeleton: 525,
  weapon_knife_kukri: 526,
  studded_brokenfang_gloves: 4725,
  studded_bloodhound_gloves: 5027,
  sporty_gloves: 5030,
  slick_gloves: 5031,
  leather_handwraps: 5032,
  motorcycle_gloves: 5033,
  specialist_gloves: 5034,
  studded_hydra_gloves: 5035
}

const WEARS = {
  0.00: 'Factory New',
  0.07: 'Minimal Wear',
  0.15: 'Field-Tested',
  0.38: 'Well-Worn',
  0.45: 'Battle-Scarred'
}
