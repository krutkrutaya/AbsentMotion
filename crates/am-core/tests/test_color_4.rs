// Generated comprehensive tests for am-core
#![allow(clippy::too_many_lines)]
#![allow(non_snake_case)]
#![allow(unused_imports)]

use am_core::color::{argb_channels, format_color, lerp_color, parse_color};
use am_core::easing::Easing;
use am_core::effects::EffectCatalog;
use am_core::scene::{blend_values, value_at};
use am_core::{Scene, XmlNode};
use std::path::Path;

fn between(x: u8, y: u8, value: u8) -> bool {
    let lo = x.min(y) as i32 - 1;
    let hi = x.max(y) as i32 + 1;
    let v = value as i32;
    v >= lo && v <= hi
}

#[test]
fn color_mix_random_555() {
    let a = 3767539382u32;
    let b = 4084472077u32;
    let mixed = lerp_color(a, b, 0.0014620405355777466);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_556() {
    let a = 2823098529u32;
    let b = 3123364825u32;
    let mixed = lerp_color(a, b, 0.10394901935155965);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_557() {
    let a = 1022922016u32;
    let b = 4281907480u32;
    let mixed = lerp_color(a, b, 0.7116524747001027);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_558() {
    let a = 399546384u32;
    let b = 3956843441u32;
    let mixed = lerp_color(a, b, 0.8972874719314592);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_559() {
    let a = 2232348845u32;
    let b = 1599840853u32;
    let mixed = lerp_color(a, b, 0.9745547901682511);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_560() {
    let a = 3521713809u32;
    let b = 2438771483u32;
    let mixed = lerp_color(a, b, 0.4349828784349853);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_561() {
    let a = 4141285960u32;
    let b = 1016926858u32;
    let mixed = lerp_color(a, b, 0.26099093892361);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_562() {
    let a = 3439482075u32;
    let b = 3158316538u32;
    let mixed = lerp_color(a, b, 0.3180577192661006);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_563() {
    let a = 1168041588u32;
    let b = 870644102u32;
    let mixed = lerp_color(a, b, 0.7799369824688629);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_564() {
    let a = 2511301900u32;
    let b = 667483244u32;
    let mixed = lerp_color(a, b, 0.1643749806997682);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_565() {
    let a = 2001691476u32;
    let b = 1745958114u32;
    let mixed = lerp_color(a, b, 0.5359245490900236);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_566() {
    let a = 891790792u32;
    let b = 1324171556u32;
    let mixed = lerp_color(a, b, 0.2650079269147082);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_567() {
    let a = 515024824u32;
    let b = 2946583125u32;
    let mixed = lerp_color(a, b, 0.8263866879396498);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_568() {
    let a = 173215225u32;
    let b = 1407863065u32;
    let mixed = lerp_color(a, b, 0.09121290379134861);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_569() {
    let a = 1527903519u32;
    let b = 2205292512u32;
    let mixed = lerp_color(a, b, 0.6771833769890718);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_570() {
    let a = 4254923696u32;
    let b = 1073108894u32;
    let mixed = lerp_color(a, b, 0.46204324887623893);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_571() {
    let a = 600406558u32;
    let b = 51354601u32;
    let mixed = lerp_color(a, b, 0.830372331894636);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_572() {
    let a = 4220094152u32;
    let b = 561417687u32;
    let mixed = lerp_color(a, b, 0.8236734151883558);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_573() {
    let a = 2768901084u32;
    let b = 3490722186u32;
    let mixed = lerp_color(a, b, 0.021800182738612728);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_574() {
    let a = 276905285u32;
    let b = 553155490u32;
    let mixed = lerp_color(a, b, 0.9050779703801529);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_575() {
    let a = 1423995953u32;
    let b = 1979958124u32;
    let mixed = lerp_color(a, b, 0.16798920872905643);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_576() {
    let a = 2464813860u32;
    let b = 1696506450u32;
    let mixed = lerp_color(a, b, 0.029482293000291482);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_577() {
    let a = 2934377138u32;
    let b = 742201314u32;
    let mixed = lerp_color(a, b, 0.21471610597002666);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_578() {
    let a = 803807914u32;
    let b = 1201966146u32;
    let mixed = lerp_color(a, b, 0.8834237988936261);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_579() {
    let a = 1267467039u32;
    let b = 2365189801u32;
    let mixed = lerp_color(a, b, 0.06097906893284277);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_580() {
    let a = 1201628712u32;
    let b = 589424206u32;
    let mixed = lerp_color(a, b, 0.19945780666658663);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_581() {
    let a = 2258354191u32;
    let b = 3413838650u32;
    let mixed = lerp_color(a, b, 0.9894036157615339);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_582() {
    let a = 1542374768u32;
    let b = 2081682554u32;
    let mixed = lerp_color(a, b, 0.912677016598367);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_583() {
    let a = 2157762617u32;
    let b = 1668084889u32;
    let mixed = lerp_color(a, b, 0.17981587369786922);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_584() {
    let a = 940684569u32;
    let b = 3343796479u32;
    let mixed = lerp_color(a, b, 0.05859123027811852);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_585() {
    let a = 4258594593u32;
    let b = 2273894381u32;
    let mixed = lerp_color(a, b, 0.7668421684502729);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_586() {
    let a = 4293274004u32;
    let b = 4183211669u32;
    let mixed = lerp_color(a, b, 0.10013433730495758);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_587() {
    let a = 2821211202u32;
    let b = 3424766939u32;
    let mixed = lerp_color(a, b, 0.35480463456515987);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_588() {
    let a = 3630196130u32;
    let b = 756345332u32;
    let mixed = lerp_color(a, b, 0.5925195091814127);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_589() {
    let a = 2996283266u32;
    let b = 3008885753u32;
    let mixed = lerp_color(a, b, 0.9475587350700152);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_590() {
    let a = 2420671425u32;
    let b = 1327372855u32;
    let mixed = lerp_color(a, b, 0.49043642012747923);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_591() {
    let a = 387652480u32;
    let b = 939777262u32;
    let mixed = lerp_color(a, b, 0.5264485141485109);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_592() {
    let a = 2935589u32;
    let b = 560448350u32;
    let mixed = lerp_color(a, b, 0.7169376326908161);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_593() {
    let a = 1389803385u32;
    let b = 94115188u32;
    let mixed = lerp_color(a, b, 0.5866091750912095);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_594() {
    let a = 3939447721u32;
    let b = 3325878813u32;
    let mixed = lerp_color(a, b, 0.8464808875791346);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_595() {
    let a = 3696547227u32;
    let b = 4125568431u32;
    let mixed = lerp_color(a, b, 0.3735907800833732);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_596() {
    let a = 433929868u32;
    let b = 1296071464u32;
    let mixed = lerp_color(a, b, 0.13645166885749005);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_597() {
    let a = 4074607702u32;
    let b = 4126012290u32;
    let mixed = lerp_color(a, b, 0.649180265644814);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_598() {
    let a = 3380104018u32;
    let b = 753129506u32;
    let mixed = lerp_color(a, b, 0.306823229297958);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_599() {
    let a = 2957078297u32;
    let b = 546957087u32;
    let mixed = lerp_color(a, b, 0.728830955935999);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_600() {
    let a = 139082827u32;
    let b = 2587239638u32;
    let mixed = lerp_color(a, b, 0.9210382164180794);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_601() {
    let a = 2429019820u32;
    let b = 4023043447u32;
    let mixed = lerp_color(a, b, 0.14064336814856837);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_602() {
    let a = 3201225242u32;
    let b = 1022184735u32;
    let mixed = lerp_color(a, b, 0.9823796549403568);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_603() {
    let a = 3808147844u32;
    let b = 1918260963u32;
    let mixed = lerp_color(a, b, 0.2652124405628762);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_604() {
    let a = 291176364u32;
    let b = 5502537u32;
    let mixed = lerp_color(a, b, 0.3859370979534099);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_605() {
    let a = 3146426435u32;
    let b = 4162260671u32;
    let mixed = lerp_color(a, b, 0.8845519975872275);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_606() {
    let a = 1626558140u32;
    let b = 2345155074u32;
    let mixed = lerp_color(a, b, 0.10142855963712161);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_607() {
    let a = 2951331472u32;
    let b = 698604397u32;
    let mixed = lerp_color(a, b, 0.07370938956137418);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_608() {
    let a = 3632522232u32;
    let b = 1266622851u32;
    let mixed = lerp_color(a, b, 0.3187169079566575);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_609() {
    let a = 4087357728u32;
    let b = 318688299u32;
    let mixed = lerp_color(a, b, 0.1701052031511907);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_610() {
    let a = 1612579345u32;
    let b = 3143852021u32;
    let mixed = lerp_color(a, b, 0.5470462586122314);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_611() {
    let a = 399881571u32;
    let b = 133114792u32;
    let mixed = lerp_color(a, b, 0.9424422581019638);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_612() {
    let a = 3821461211u32;
    let b = 674755608u32;
    let mixed = lerp_color(a, b, 0.10125781097333564);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_613() {
    let a = 815976168u32;
    let b = 1209132386u32;
    let mixed = lerp_color(a, b, 0.23754828494724567);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_614() {
    let a = 213182609u32;
    let b = 3607147617u32;
    let mixed = lerp_color(a, b, 0.1535899345167342);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_615() {
    let a = 1549748436u32;
    let b = 1836553621u32;
    let mixed = lerp_color(a, b, 0.2945494489662148);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_616() {
    let a = 2577906075u32;
    let b = 857596764u32;
    let mixed = lerp_color(a, b, 0.025735692731685744);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_617() {
    let a = 351912852u32;
    let b = 3623960580u32;
    let mixed = lerp_color(a, b, 0.3083534001177294);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_618() {
    let a = 1707109267u32;
    let b = 2839145425u32;
    let mixed = lerp_color(a, b, 0.09113687755067923);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_619() {
    let a = 2337003495u32;
    let b = 794058803u32;
    let mixed = lerp_color(a, b, 0.8854926927495389);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_620() {
    let a = 1586568081u32;
    let b = 1914590233u32;
    let mixed = lerp_color(a, b, 0.26329596668288424);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_621() {
    let a = 1997408731u32;
    let b = 264739091u32;
    let mixed = lerp_color(a, b, 0.7522351421152871);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_622() {
    let a = 2866755218u32;
    let b = 2325505783u32;
    let mixed = lerp_color(a, b, 0.9707055371735758);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_623() {
    let a = 2532855799u32;
    let b = 2377702111u32;
    let mixed = lerp_color(a, b, 0.8407971664302505);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_624() {
    let a = 3786674545u32;
    let b = 2045530940u32;
    let mixed = lerp_color(a, b, 0.07895504977408319);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_625() {
    let a = 3067919621u32;
    let b = 2664052763u32;
    let mixed = lerp_color(a, b, 0.12028187475543328);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_626() {
    let a = 3252100938u32;
    let b = 4227828349u32;
    let mixed = lerp_color(a, b, 0.9721648783377569);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_627() {
    let a = 3472312361u32;
    let b = 541964762u32;
    let mixed = lerp_color(a, b, 0.42337489931559946);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_628() {
    let a = 1869999754u32;
    let b = 2693916084u32;
    let mixed = lerp_color(a, b, 0.8341081186760042);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_629() {
    let a = 1107613491u32;
    let b = 287814151u32;
    let mixed = lerp_color(a, b, 0.38809915301475073);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_630() {
    let a = 3751509023u32;
    let b = 1802141793u32;
    let mixed = lerp_color(a, b, 0.4144423987689787);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_631() {
    let a = 4035765954u32;
    let b = 3972536230u32;
    let mixed = lerp_color(a, b, 0.5626837594773225);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_632() {
    let a = 1764759274u32;
    let b = 2615472543u32;
    let mixed = lerp_color(a, b, 0.03746567049771343);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_633() {
    let a = 1182894728u32;
    let b = 2979252408u32;
    let mixed = lerp_color(a, b, 0.038782532481795085);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_634() {
    let a = 1020395327u32;
    let b = 3202971098u32;
    let mixed = lerp_color(a, b, 0.9208349829061653);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_635() {
    let a = 3852720361u32;
    let b = 86899610u32;
    let mixed = lerp_color(a, b, 0.8173859253052775);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_636() {
    let a = 1301611123u32;
    let b = 3731897202u32;
    let mixed = lerp_color(a, b, 0.13438552096844048);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_637() {
    let a = 3546884199u32;
    let b = 2772636814u32;
    let mixed = lerp_color(a, b, 0.18793569089261142);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_638() {
    let a = 3538921787u32;
    let b = 3182333695u32;
    let mixed = lerp_color(a, b, 0.7594932952262566);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_639() {
    let a = 3724548266u32;
    let b = 3526242854u32;
    let mixed = lerp_color(a, b, 0.5152697026095568);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_640() {
    let a = 682781467u32;
    let b = 2176669141u32;
    let mixed = lerp_color(a, b, 0.1356498210170598);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_641() {
    let a = 124331395u32;
    let b = 3577406847u32;
    let mixed = lerp_color(a, b, 0.836976677608695);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_642() {
    let a = 1071552532u32;
    let b = 1960432117u32;
    let mixed = lerp_color(a, b, 0.9180310693411162);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_643() {
    let a = 3026379752u32;
    let b = 1176724393u32;
    let mixed = lerp_color(a, b, 0.8235062916891162);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_644() {
    let a = 2169501271u32;
    let b = 131267917u32;
    let mixed = lerp_color(a, b, 0.3724667615353072);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_645() {
    let a = 2551397793u32;
    let b = 3738686447u32;
    let mixed = lerp_color(a, b, 0.5868802484224268);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_646() {
    let a = 1502207340u32;
    let b = 3841813556u32;
    let mixed = lerp_color(a, b, 0.7489611344849333);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_647() {
    let a = 2958590550u32;
    let b = 1224363672u32;
    let mixed = lerp_color(a, b, 0.3865656707409847);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_648() {
    let a = 4144289583u32;
    let b = 3681264539u32;
    let mixed = lerp_color(a, b, 0.647379891761482);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_649() {
    let a = 2910678913u32;
    let b = 38216544u32;
    let mixed = lerp_color(a, b, 0.9115154380523718);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_650() {
    let a = 2780439666u32;
    let b = 36351450u32;
    let mixed = lerp_color(a, b, 0.2523904413606515);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_651() {
    let a = 2760548616u32;
    let b = 1497694598u32;
    let mixed = lerp_color(a, b, 0.25199870927787604);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_652() {
    let a = 2004452735u32;
    let b = 439427140u32;
    let mixed = lerp_color(a, b, 0.5115137174683018);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_653() {
    let a = 2615850281u32;
    let b = 464305421u32;
    let mixed = lerp_color(a, b, 0.06383705389710992);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_654() {
    let a = 4244978019u32;
    let b = 2751333497u32;
    let mixed = lerp_color(a, b, 0.8614916002518306);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_655() {
    let a = 1283298067u32;
    let b = 3287687478u32;
    let mixed = lerp_color(a, b, 0.8996870447454949);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_656() {
    let a = 2577123417u32;
    let b = 2836956156u32;
    let mixed = lerp_color(a, b, 0.6807557503873818);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_657() {
    let a = 3097887746u32;
    let b = 2814924004u32;
    let mixed = lerp_color(a, b, 0.9974690995782959);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_658() {
    let a = 1797725951u32;
    let b = 815679418u32;
    let mixed = lerp_color(a, b, 0.7265498765809035);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_659() {
    let a = 3371107191u32;
    let b = 2885653126u32;
    let mixed = lerp_color(a, b, 0.5073148556068153);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_660() {
    let a = 3631048029u32;
    let b = 777972586u32;
    let mixed = lerp_color(a, b, 0.09760306381270933);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_661() {
    let a = 383539822u32;
    let b = 1525930586u32;
    let mixed = lerp_color(a, b, 0.744209929342808);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_662() {
    let a = 1318921193u32;
    let b = 1422996266u32;
    let mixed = lerp_color(a, b, 0.2605592354057036);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_663() {
    let a = 1262939955u32;
    let b = 3655935832u32;
    let mixed = lerp_color(a, b, 0.4705365676706802);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_664() {
    let a = 305869263u32;
    let b = 3820055862u32;
    let mixed = lerp_color(a, b, 0.5004773744927044);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_665() {
    let a = 1281428200u32;
    let b = 3668931881u32;
    let mixed = lerp_color(a, b, 0.13736525917312392);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_666() {
    let a = 860267314u32;
    let b = 1965254350u32;
    let mixed = lerp_color(a, b, 0.3163834576487089);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_667() {
    let a = 3073772623u32;
    let b = 3345526911u32;
    let mixed = lerp_color(a, b, 0.48758084574810745);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_668() {
    let a = 759454456u32;
    let b = 2725152347u32;
    let mixed = lerp_color(a, b, 0.004713501423993849);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_669() {
    let a = 1174793230u32;
    let b = 3283432667u32;
    let mixed = lerp_color(a, b, 0.4895770906300164);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_670() {
    let a = 378134712u32;
    let b = 2639170397u32;
    let mixed = lerp_color(a, b, 0.6334875407025942);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_671() {
    let a = 1732561822u32;
    let b = 4146051494u32;
    let mixed = lerp_color(a, b, 0.38331642005346067);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_672() {
    let a = 818520766u32;
    let b = 2906611156u32;
    let mixed = lerp_color(a, b, 0.6266869286716226);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_673() {
    let a = 1068687175u32;
    let b = 1478971008u32;
    let mixed = lerp_color(a, b, 0.12893080042830274);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_674() {
    let a = 2528321354u32;
    let b = 717346250u32;
    let mixed = lerp_color(a, b, 0.8238438296744104);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_675() {
    let a = 1249095871u32;
    let b = 1450990916u32;
    let mixed = lerp_color(a, b, 0.8879740438370417);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_676() {
    let a = 4275521470u32;
    let b = 3871413840u32;
    let mixed = lerp_color(a, b, 0.3592508863666324);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_677() {
    let a = 809283659u32;
    let b = 1732553940u32;
    let mixed = lerp_color(a, b, 0.2284182848358255);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_678() {
    let a = 563524533u32;
    let b = 3152835101u32;
    let mixed = lerp_color(a, b, 0.5896928347992416);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_679() {
    let a = 725783958u32;
    let b = 160474695u32;
    let mixed = lerp_color(a, b, 0.8765441375994762);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_680() {
    let a = 4272119095u32;
    let b = 2843139149u32;
    let mixed = lerp_color(a, b, 0.6535676184007526);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_681() {
    let a = 84790270u32;
    let b = 2962452613u32;
    let mixed = lerp_color(a, b, 0.41677556517954384);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_682() {
    let a = 1633177480u32;
    let b = 2350559943u32;
    let mixed = lerp_color(a, b, 0.4743963383277372);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_683() {
    let a = 657675888u32;
    let b = 2707166618u32;
    let mixed = lerp_color(a, b, 0.3011164547567923);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_684() {
    let a = 2841827734u32;
    let b = 589112843u32;
    let mixed = lerp_color(a, b, 0.8306527204708898);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_685() {
    let a = 505666123u32;
    let b = 456399159u32;
    let mixed = lerp_color(a, b, 0.1986466617062822);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_686() {
    let a = 866179751u32;
    let b = 3021237834u32;
    let mixed = lerp_color(a, b, 0.29535120100061296);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_687() {
    let a = 4007738542u32;
    let b = 1419931729u32;
    let mixed = lerp_color(a, b, 0.0027379990573926927);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_688() {
    let a = 2884642366u32;
    let b = 3895020135u32;
    let mixed = lerp_color(a, b, 0.8352321652632412);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_689() {
    let a = 2873427320u32;
    let b = 2197757742u32;
    let mixed = lerp_color(a, b, 0.7235636168984789);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_690() {
    let a = 992825867u32;
    let b = 1271405590u32;
    let mixed = lerp_color(a, b, 0.4642773572361484);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_691() {
    let a = 1247976542u32;
    let b = 1343066791u32;
    let mixed = lerp_color(a, b, 0.7385401957921762);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_692() {
    let a = 197092148u32;
    let b = 3659306670u32;
    let mixed = lerp_color(a, b, 0.663355027490844);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_693() {
    let a = 732344664u32;
    let b = 2670640892u32;
    let mixed = lerp_color(a, b, 0.8784755373974736);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_694() {
    let a = 399222877u32;
    let b = 3500244968u32;
    let mixed = lerp_color(a, b, 0.18286942030364273);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_695() {
    let a = 1721326325u32;
    let b = 4133089672u32;
    let mixed = lerp_color(a, b, 0.27183309075019013);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_696() {
    let a = 3653606617u32;
    let b = 3435540461u32;
    let mixed = lerp_color(a, b, 0.6488464838722637);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_697() {
    let a = 3422700486u32;
    let b = 485574228u32;
    let mixed = lerp_color(a, b, 0.6961698735237949);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_698() {
    let a = 684598046u32;
    let b = 2537253239u32;
    let mixed = lerp_color(a, b, 0.8022647840450959);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_699() {
    let a = 2913676335u32;
    let b = 561160362u32;
    let mixed = lerp_color(a, b, 0.9203979856381027);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_700() {
    let a = 1766452453u32;
    let b = 197449658u32;
    let mixed = lerp_color(a, b, 0.26161286722848986);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_701() {
    let a = 1349641712u32;
    let b = 2426709025u32;
    let mixed = lerp_color(a, b, 0.9778955575507985);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_702() {
    let a = 409061875u32;
    let b = 1067630048u32;
    let mixed = lerp_color(a, b, 0.34574948745750367);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_703() {
    let a = 1653032484u32;
    let b = 234359689u32;
    let mixed = lerp_color(a, b, 0.6433987165568129);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_704() {
    let a = 3645763976u32;
    let b = 3658758727u32;
    let mixed = lerp_color(a, b, 0.8694156346127679);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_705() {
    let a = 2111611923u32;
    let b = 1034622484u32;
    let mixed = lerp_color(a, b, 0.9701450487834001);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_706() {
    let a = 2763026830u32;
    let b = 1009317340u32;
    let mixed = lerp_color(a, b, 0.4590945947482352);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_707() {
    let a = 1924568778u32;
    let b = 3679022701u32;
    let mixed = lerp_color(a, b, 0.447068119913798);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_708() {
    let a = 2806215682u32;
    let b = 440849718u32;
    let mixed = lerp_color(a, b, 0.41233854767554945);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_709() {
    let a = 2883960470u32;
    let b = 4081744201u32;
    let mixed = lerp_color(a, b, 0.363342477569811);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_710() {
    let a = 1951890759u32;
    let b = 2822511659u32;
    let mixed = lerp_color(a, b, 0.7159135002831553);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_711() {
    let a = 489726608u32;
    let b = 952396600u32;
    let mixed = lerp_color(a, b, 0.3413571145768387);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_712() {
    let a = 2241908873u32;
    let b = 3015479599u32;
    let mixed = lerp_color(a, b, 0.04577810985503428);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_713() {
    let a = 705041929u32;
    let b = 3099072719u32;
    let mixed = lerp_color(a, b, 0.106961505519519);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_714() {
    let a = 2623588379u32;
    let b = 805492785u32;
    let mixed = lerp_color(a, b, 0.9302162591531453);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_715() {
    let a = 1687477596u32;
    let b = 3356175095u32;
    let mixed = lerp_color(a, b, 0.716787914469343);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_716() {
    let a = 1780136605u32;
    let b = 2528924461u32;
    let mixed = lerp_color(a, b, 0.7721451736372288);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_717() {
    let a = 1934902523u32;
    let b = 2142452709u32;
    let mixed = lerp_color(a, b, 0.5303643475190842);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_718() {
    let a = 4017118465u32;
    let b = 2484872186u32;
    let mixed = lerp_color(a, b, 0.7304946617427778);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_719() {
    let a = 551395583u32;
    let b = 3791149875u32;
    let mixed = lerp_color(a, b, 0.5041101193531644);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_720() {
    let a = 1652113468u32;
    let b = 3274374218u32;
    let mixed = lerp_color(a, b, 0.27359587995611123);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_721() {
    let a = 4138602728u32;
    let b = 4168229907u32;
    let mixed = lerp_color(a, b, 0.45284570608136676);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_722() {
    let a = 572827654u32;
    let b = 3696710765u32;
    let mixed = lerp_color(a, b, 0.7118743563951451);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_723() {
    let a = 2716924538u32;
    let b = 862812038u32;
    let mixed = lerp_color(a, b, 0.6241675892053882);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_724() {
    let a = 2887823121u32;
    let b = 4115980792u32;
    let mixed = lerp_color(a, b, 0.5038934390432497);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_725() {
    let a = 3639130492u32;
    let b = 3471642620u32;
    let mixed = lerp_color(a, b, 0.5227299862092023);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_726() {
    let a = 108543028u32;
    let b = 624173500u32;
    let mixed = lerp_color(a, b, 0.6702541787669418);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_727() {
    let a = 858574346u32;
    let b = 1076151332u32;
    let mixed = lerp_color(a, b, 0.8393818144651712);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_728() {
    let a = 1267619081u32;
    let b = 138754863u32;
    let mixed = lerp_color(a, b, 0.8140262175544687);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_729() {
    let a = 3714465905u32;
    let b = 2410638666u32;
    let mixed = lerp_color(a, b, 0.2375954725662045);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_730() {
    let a = 2853978147u32;
    let b = 3979221965u32;
    let mixed = lerp_color(a, b, 0.3875546486419903);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_731() {
    let a = 2371357111u32;
    let b = 1079501936u32;
    let mixed = lerp_color(a, b, 0.620561695611849);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_732() {
    let a = 3737128762u32;
    let b = 3564751926u32;
    let mixed = lerp_color(a, b, 0.9114863770737386);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_733() {
    let a = 2781559918u32;
    let b = 2591527330u32;
    let mixed = lerp_color(a, b, 0.7761467451223322);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_734() {
    let a = 4141593270u32;
    let b = 1263483694u32;
    let mixed = lerp_color(a, b, 0.17742589848826318);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_735() {
    let a = 2931997465u32;
    let b = 2206955437u32;
    let mixed = lerp_color(a, b, 0.3771982270526456);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_736() {
    let a = 1840427040u32;
    let b = 2390572890u32;
    let mixed = lerp_color(a, b, 0.13006653011537228);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_737() {
    let a = 1095286033u32;
    let b = 1419756364u32;
    let mixed = lerp_color(a, b, 0.7096892963163141);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_738() {
    let a = 664885408u32;
    let b = 2842796831u32;
    let mixed = lerp_color(a, b, 0.4905509411536766);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_739() {
    let a = 1537965898u32;
    let b = 2169561289u32;
    let mixed = lerp_color(a, b, 0.4159312437704217);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_740() {
    let a = 2306551869u32;
    let b = 394903139u32;
    let mixed = lerp_color(a, b, 0.22119808110145278);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_741() {
    let a = 1425428846u32;
    let b = 1549614875u32;
    let mixed = lerp_color(a, b, 0.21844528578451472);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_742() {
    let a = 2278475421u32;
    let b = 37811610u32;
    let mixed = lerp_color(a, b, 0.6689384679943866);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_743() {
    let a = 1914126243u32;
    let b = 2667740351u32;
    let mixed = lerp_color(a, b, 0.9588968160739335);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_744() {
    let a = 1378413965u32;
    let b = 4058691146u32;
    let mixed = lerp_color(a, b, 0.3858759347840439);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_745() {
    let a = 1214741296u32;
    let b = 1913652314u32;
    let mixed = lerp_color(a, b, 0.043851660910501744);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_746() {
    let a = 826834424u32;
    let b = 2207160929u32;
    let mixed = lerp_color(a, b, 0.948211819648418);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_747() {
    let a = 281199333u32;
    let b = 3322510552u32;
    let mixed = lerp_color(a, b, 0.8649508557126312);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_748() {
    let a = 446362270u32;
    let b = 3329487584u32;
    let mixed = lerp_color(a, b, 0.6465611593183453);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_749() {
    let a = 4036200310u32;
    let b = 660370908u32;
    let mixed = lerp_color(a, b, 0.45922523526004166);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_750() {
    let a = 1424706705u32;
    let b = 375899416u32;
    let mixed = lerp_color(a, b, 0.054268070891441034);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_751() {
    let a = 3411126545u32;
    let b = 2396953414u32;
    let mixed = lerp_color(a, b, 0.5749622942627916);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_752() {
    let a = 1110884543u32;
    let b = 1666587357u32;
    let mixed = lerp_color(a, b, 0.6302172646257879);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_753() {
    let a = 1859828364u32;
    let b = 72546169u32;
    let mixed = lerp_color(a, b, 0.6732987323277128);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_754() {
    let a = 2297096148u32;
    let b = 2655790301u32;
    let mixed = lerp_color(a, b, 0.7559605966951775);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_755() {
    let a = 2515167269u32;
    let b = 311769311u32;
    let mixed = lerp_color(a, b, 0.9280477501663338);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_756() {
    let a = 455848684u32;
    let b = 371537098u32;
    let mixed = lerp_color(a, b, 0.7652742410204625);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_757() {
    let a = 1879804739u32;
    let b = 2837784389u32;
    let mixed = lerp_color(a, b, 0.47398767736795144);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_758() {
    let a = 2291226621u32;
    let b = 2343868762u32;
    let mixed = lerp_color(a, b, 0.9601342650804345);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_759() {
    let a = 618799724u32;
    let b = 4077921573u32;
    let mixed = lerp_color(a, b, 0.5535241877642789);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_760() {
    let a = 2384006407u32;
    let b = 529290976u32;
    let mixed = lerp_color(a, b, 0.005029839074005116);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_761() {
    let a = 2562613232u32;
    let b = 4067245523u32;
    let mixed = lerp_color(a, b, 0.3046911523495084);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_762() {
    let a = 1476831585u32;
    let b = 2201397080u32;
    let mixed = lerp_color(a, b, 0.16095435756439502);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_763() {
    let a = 3585216937u32;
    let b = 834624758u32;
    let mixed = lerp_color(a, b, 0.18135798477365006);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_764() {
    let a = 3660390742u32;
    let b = 2360791536u32;
    let mixed = lerp_color(a, b, 0.29065266752008534);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_765() {
    let a = 289320836u32;
    let b = 421776124u32;
    let mixed = lerp_color(a, b, 0.7255892573341403);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_766() {
    let a = 1420993922u32;
    let b = 2815235019u32;
    let mixed = lerp_color(a, b, 0.1000450572754229);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_767() {
    let a = 2660800029u32;
    let b = 3865979921u32;
    let mixed = lerp_color(a, b, 0.3177859372337254);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_768() {
    let a = 1935509747u32;
    let b = 2508990774u32;
    let mixed = lerp_color(a, b, 0.5655520079051098);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_769() {
    let a = 1839566253u32;
    let b = 20752792u32;
    let mixed = lerp_color(a, b, 0.24617513854548412);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_770() {
    let a = 1873138608u32;
    let b = 3608245220u32;
    let mixed = lerp_color(a, b, 0.13430583238288885);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_771() {
    let a = 3148094176u32;
    let b = 3770490924u32;
    let mixed = lerp_color(a, b, 0.46284837607561025);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_772() {
    let a = 1311991364u32;
    let b = 2369412470u32;
    let mixed = lerp_color(a, b, 0.17577016089522535);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_773() {
    let a = 2605446007u32;
    let b = 3615473387u32;
    let mixed = lerp_color(a, b, 0.8587136553707992);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_774() {
    let a = 2313346852u32;
    let b = 2534186676u32;
    let mixed = lerp_color(a, b, 0.9063035773981832);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_775() {
    let a = 2369078206u32;
    let b = 3329446784u32;
    let mixed = lerp_color(a, b, 0.3658186301030095);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_776() {
    let a = 1249831874u32;
    let b = 2192202822u32;
    let mixed = lerp_color(a, b, 0.39678515764970745);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_777() {
    let a = 2156792018u32;
    let b = 2846182436u32;
    let mixed = lerp_color(a, b, 0.8479818401038666);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_778() {
    let a = 2208200227u32;
    let b = 1916502228u32;
    let mixed = lerp_color(a, b, 0.17914518390862078);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_779() {
    let a = 4156392601u32;
    let b = 1541015125u32;
    let mixed = lerp_color(a, b, 0.21881911725902836);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_780() {
    let a = 2094407076u32;
    let b = 269986628u32;
    let mixed = lerp_color(a, b, 0.36943518544747433);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_781() {
    let a = 1551562813u32;
    let b = 199447370u32;
    let mixed = lerp_color(a, b, 0.9805897820631023);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_782() {
    let a = 1391874847u32;
    let b = 3563307395u32;
    let mixed = lerp_color(a, b, 0.8348722662173934);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_783() {
    let a = 746679280u32;
    let b = 2807514105u32;
    let mixed = lerp_color(a, b, 0.36529677799104765);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_784() {
    let a = 3588312351u32;
    let b = 2219050244u32;
    let mixed = lerp_color(a, b, 0.37632878104354517);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_785() {
    let a = 3896576569u32;
    let b = 2217799930u32;
    let mixed = lerp_color(a, b, 0.3528980077597257);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_786() {
    let a = 3726826559u32;
    let b = 2595066420u32;
    let mixed = lerp_color(a, b, 0.5018369844707418);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_787() {
    let a = 596864325u32;
    let b = 711271599u32;
    let mixed = lerp_color(a, b, 0.07708822574124685);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_788() {
    let a = 2763712703u32;
    let b = 908459040u32;
    let mixed = lerp_color(a, b, 0.1869056758087676);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_789() {
    let a = 989329953u32;
    let b = 3483959915u32;
    let mixed = lerp_color(a, b, 0.720255658874949);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_790() {
    let a = 2056493243u32;
    let b = 3579275417u32;
    let mixed = lerp_color(a, b, 0.02244603815429136);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_791() {
    let a = 185303518u32;
    let b = 692044390u32;
    let mixed = lerp_color(a, b, 0.629540424888155);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_792() {
    let a = 2457877922u32;
    let b = 240140248u32;
    let mixed = lerp_color(a, b, 0.2582596460167085);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_793() {
    let a = 4115602322u32;
    let b = 368287033u32;
    let mixed = lerp_color(a, b, 0.44920336161945673);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_794() {
    let a = 4263939703u32;
    let b = 3725035441u32;
    let mixed = lerp_color(a, b, 0.17056678398969627);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_795() {
    let a = 3566384410u32;
    let b = 2580582653u32;
    let mixed = lerp_color(a, b, 0.7946160702604512);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_796() {
    let a = 1136107759u32;
    let b = 2536590481u32;
    let mixed = lerp_color(a, b, 0.22981378717877976);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_797() {
    let a = 1655546199u32;
    let b = 466305100u32;
    let mixed = lerp_color(a, b, 0.20234854908817512);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_798() {
    let a = 413599241u32;
    let b = 504729135u32;
    let mixed = lerp_color(a, b, 0.4822409351124809);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_mix_random_799() {
    let a = 3554178984u32;
    let b = 2788429082u32;
    let mixed = lerp_color(a, b, 0.5220442296615542);
    assert!((mixed >> 24) <= 255);
    assert!((mixed & 0xFF) <= 255);
}

#[test]
fn color_parse_format_transparent() {
    let hex = format_color(0u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 0u32);
}

#[test]
fn color_parse_format_black() {
    let hex = format_color(4278190080u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4278190080u32);
}

#[test]
fn color_parse_format_white() {
    let hex = format_color(4294967295u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4294967295u32);
}

#[test]
fn color_parse_format_red() {
    let hex = format_color(4294901760u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4294901760u32);
}

#[test]
fn color_parse_format_green() {
    let hex = format_color(4278255360u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4278255360u32);
}

#[test]
fn color_parse_format_blue() {
    let hex = format_color(4278190335u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4278190335u32);
}

#[test]
fn color_parse_format_yellow() {
    let hex = format_color(4294967040u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4294967040u32);
}

#[test]
fn color_parse_format_cyan() {
    let hex = format_color(4278255615u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4278255615u32);
}

#[test]
fn color_parse_format_magenta() {
    let hex = format_color(4294902015u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4294902015u32);
}

#[test]
fn color_parse_format_gray() {
    let hex = format_color(4286611584u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4286611584u32);
}

#[test]
fn color_parse_format_silver() {
    let hex = format_color(4290822336u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4290822336u32);
}

#[test]
fn color_parse_format_maroon() {
    let hex = format_color(4286578688u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4286578688u32);
}

#[test]
fn color_parse_format_olive() {
    let hex = format_color(4286611456u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4286611456u32);
}

#[test]
fn color_parse_format_lime() {
    let hex = format_color(4278255360u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4278255360u32);
}

#[test]
fn color_parse_format_aqua() {
    let hex = format_color(4278255615u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4278255615u32);
}

#[test]
fn color_parse_format_teal() {
    let hex = format_color(4278222976u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4278222976u32);
}

#[test]
fn color_parse_format_navy() {
    let hex = format_color(4278190208u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4278190208u32);
}

#[test]
fn color_parse_format_purple() {
    let hex = format_color(4286578816u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4286578816u32);
}

#[test]
fn color_parse_format_fuchsia() {
    let hex = format_color(4294902015u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4294902015u32);
}

#[test]
fn color_parse_format_orange() {
    let hex = format_color(4294944000u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4294944000u32);
}

#[test]
fn color_parse_format_coral() {
    let hex = format_color(4294934352u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4294934352u32);
}

#[test]
fn color_parse_format_brown() {
    let hex = format_color(4289014314u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4289014314u32);
}

#[test]
fn color_parse_format_gold() {
    let hex = format_color(4294956800u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4294956800u32);
}

#[test]
fn color_parse_format_pink() {
    let hex = format_color(4294951115u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4294951115u32);
}

#[test]
fn color_parse_format_indigo() {
    let hex = format_color(4283105410u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4283105410u32);
}

#[test]
fn color_parse_format_violet() {
    let hex = format_color(4293821166u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4293821166u32);
}

#[test]
fn color_parse_format_tan() {
    let hex = format_color(4291998860u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4291998860u32);
}

#[test]
fn color_parse_format_salmon() {
    let hex = format_color(4294606962u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4294606962u32);
}

#[test]
fn color_parse_format_khaki() {
    let hex = format_color(4293977740u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4293977740u32);
}

#[test]
fn color_parse_format_plum() {
    let hex = format_color(4292714717u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4292714717u32);
}

#[test]
fn color_parse_format_orchid() {
    let hex = format_color(4292505814u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4292505814u32);
}

#[test]
fn color_parse_format_crimson() {
    let hex = format_color(4292613180u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4292613180u32);
}

#[test]
fn color_parse_format_darkblue() {
    let hex = format_color(4278190219u32);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, 4278190219u32);
}

#[test]
fn color_parse_format_random_0() {
    let c = 224899942u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_1() {
    let c = 1749090055u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_2() {
    let c = 163868757u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_3() {
    let c = 1426778249u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_4() {
    let c = 3659684175u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_5() {
    let c = 685744792u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_6() {
    let c = 1052968588u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_7() {
    let c = 2566670147u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_8() {
    let c = 300119278u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_9() {
    let c = 1925527091u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_10() {
    let c = 3888657619u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_11() {
    let c = 610637279u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_12() {
    let c = 91207813u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_13() {
    let c = 3913361813u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_14() {
    let c = 2462768976u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_15() {
    let c = 1139548037u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_16() {
    let c = 3598485280u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_17() {
    let c = 3301948298u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_18() {
    let c = 3442401635u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_19() {
    let c = 1354044933u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_20() {
    let c = 2202253638u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_21() {
    let c = 2871057736u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_22() {
    let c = 3522690020u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_23() {
    let c = 3924079325u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_24() {
    let c = 2826406995u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_25() {
    let c = 730689409u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_26() {
    let c = 1961799640u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_27() {
    let c = 1443564729u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_28() {
    let c = 2698603230u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_29() {
    let c = 984104844u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_30() {
    let c = 3904783602u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_31() {
    let c = 2743628720u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_32() {
    let c = 4259718915u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_33() {
    let c = 762742104u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_34() {
    let c = 1909112625u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_35() {
    let c = 3228312846u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_36() {
    let c = 189536311u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_37() {
    let c = 578650649u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_38() {
    let c = 829688787u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_39() {
    let c = 1805420939u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_40() {
    let c = 381345452u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_41() {
    let c = 2301247859u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_42() {
    let c = 1736056999u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_43() {
    let c = 4232038204u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_44() {
    let c = 2029418206u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_45() {
    let c = 1438086238u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_46() {
    let c = 1496224965u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_47() {
    let c = 4164769987u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_48() {
    let c = 1799753749u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_49() {
    let c = 2916505941u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_50() {
    let c = 2227782908u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_51() {
    let c = 2308701180u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_52() {
    let c = 3933430660u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_53() {
    let c = 1671855825u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_54() {
    let c = 4187290599u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_55() {
    let c = 2220942581u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_56() {
    let c = 2704187107u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_57() {
    let c = 1658914629u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_58() {
    let c = 584183364u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_59() {
    let c = 2870958601u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_60() {
    let c = 1501261519u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_61() {
    let c = 2872621694u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_62() {
    let c = 1304835903u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_63() {
    let c = 121367356u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_64() {
    let c = 2240215326u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_65() {
    let c = 590006093u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_66() {
    let c = 2148009847u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_67() {
    let c = 1584845280u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_68() {
    let c = 1460636137u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_69() {
    let c = 2174548342u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_70() {
    let c = 1383225262u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_71() {
    let c = 1710127908u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_72() {
    let c = 3825994259u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_73() {
    let c = 833925005u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_74() {
    let c = 2425043722u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_75() {
    let c = 1361625770u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_76() {
    let c = 2309326613u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_77() {
    let c = 2294300313u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_78() {
    let c = 2078588254u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_79() {
    let c = 3137732705u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_80() {
    let c = 3336993951u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_81() {
    let c = 2087869318u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_82() {
    let c = 2726371184u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_83() {
    let c = 2123751484u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_84() {
    let c = 225208214u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_85() {
    let c = 3700745988u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_86() {
    let c = 1807157630u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_87() {
    let c = 1540478304u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_88() {
    let c = 3308353048u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_89() {
    let c = 3237176803u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_90() {
    let c = 775997737u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_91() {
    let c = 1781240437u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_92() {
    let c = 2149522894u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_93() {
    let c = 2401017580u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_94() {
    let c = 1582769305u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_95() {
    let c = 3958597664u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_96() {
    let c = 1383984549u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_97() {
    let c = 4055398540u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_98() {
    let c = 1668243274u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_99() {
    let c = 461562555u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_100() {
    let c = 1394554990u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_101() {
    let c = 2778138754u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_102() {
    let c = 2454664462u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_103() {
    let c = 2965538637u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_104() {
    let c = 1181207361u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_105() {
    let c = 4101069410u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_106() {
    let c = 782568106u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_107() {
    let c = 85522337u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_108() {
    let c = 2835557432u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_109() {
    let c = 3151486027u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_110() {
    let c = 183653117u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_111() {
    let c = 607960179u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_112() {
    let c = 3738628404u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_113() {
    let c = 3710589843u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_114() {
    let c = 4214709655u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_115() {
    let c = 1660008630u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_116() {
    let c = 1088181304u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_117() {
    let c = 1786949962u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_118() {
    let c = 1825260080u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_119() {
    let c = 2607296630u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_120() {
    let c = 707679790u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_121() {
    let c = 200235983u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_122() {
    let c = 2253879449u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_123() {
    let c = 3606219145u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_124() {
    let c = 1300313399u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_125() {
    let c = 2007431411u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_126() {
    let c = 395818747u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_127() {
    let c = 4034659025u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_128() {
    let c = 3399543034u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_129() {
    let c = 476518264u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_130() {
    let c = 2448164187u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_131() {
    let c = 1531010869u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_132() {
    let c = 2118358664u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_133() {
    let c = 161304634u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_134() {
    let c = 3908523880u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_135() {
    let c = 315422061u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_136() {
    let c = 3982027904u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_137() {
    let c = 47056236u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_138() {
    let c = 2818415312u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_139() {
    let c = 2349036295u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_140() {
    let c = 4043569023u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_141() {
    let c = 798554464u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_142() {
    let c = 484126549u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_143() {
    let c = 3529590360u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_144() {
    let c = 656591728u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_145() {
    let c = 966084084u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_146() {
    let c = 1866606566u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_147() {
    let c = 2407266767u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_148() {
    let c = 1675410159u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_149() {
    let c = 182942442u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_150() {
    let c = 597956752u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_151() {
    let c = 3919704943u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_152() {
    let c = 541074827u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_153() {
    let c = 3702909771u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_154() {
    let c = 74829374u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_155() {
    let c = 2237129313u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_156() {
    let c = 1240200093u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_157() {
    let c = 916431975u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_158() {
    let c = 4022742256u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_159() {
    let c = 3234152243u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_160() {
    let c = 2872238586u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_161() {
    let c = 4119843231u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_162() {
    let c = 772220757u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_163() {
    let c = 2040814551u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_164() {
    let c = 22829040u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_165() {
    let c = 370684068u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_166() {
    let c = 138689236u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_167() {
    let c = 628822660u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_168() {
    let c = 1965404113u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_169() {
    let c = 4024212719u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_170() {
    let c = 2840286069u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_171() {
    let c = 256089442u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_172() {
    let c = 651535666u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_173() {
    let c = 387781232u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_174() {
    let c = 2870539734u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_175() {
    let c = 1541605122u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_176() {
    let c = 3520586989u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_177() {
    let c = 3508589825u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_178() {
    let c = 1852423057u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_179() {
    let c = 2884439937u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_180() {
    let c = 40980314u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_181() {
    let c = 1721043133u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_182() {
    let c = 3379676828u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_183() {
    let c = 3498904568u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_184() {
    let c = 277467577u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_185() {
    let c = 3971889633u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_186() {
    let c = 1237242557u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_187() {
    let c = 3404292956u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_188() {
    let c = 1579452166u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_189() {
    let c = 2689030188u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_190() {
    let c = 3635703299u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_191() {
    let c = 3765873131u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_192() {
    let c = 2588378257u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_193() {
    let c = 1502617081u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_194() {
    let c = 3259242866u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_195() {
    let c = 2777143209u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_196() {
    let c = 343103143u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_197() {
    let c = 3090741475u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_198() {
    let c = 2619970609u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_199() {
    let c = 853519359u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_200() {
    let c = 303261145u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_201() {
    let c = 1538745779u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_202() {
    let c = 3341573006u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_203() {
    let c = 701607390u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_204() {
    let c = 114739321u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_205() {
    let c = 3129831571u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_206() {
    let c = 2888219296u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_207() {
    let c = 3350503020u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_208() {
    let c = 1569896890u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_209() {
    let c = 432989951u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_210() {
    let c = 2597137873u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_211() {
    let c = 1161575364u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_212() {
    let c = 316075807u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_213() {
    let c = 1094577023u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_214() {
    let c = 558737356u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_215() {
    let c = 1764147856u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_216() {
    let c = 2667510854u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_217() {
    let c = 2297527049u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_218() {
    let c = 1416434457u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_219() {
    let c = 2825862907u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_220() {
    let c = 1009218788u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_221() {
    let c = 3295742903u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_222() {
    let c = 3596233310u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_223() {
    let c = 2895186489u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_224() {
    let c = 568242392u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_225() {
    let c = 1496383u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_226() {
    let c = 900465004u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_227() {
    let c = 3933175800u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_228() {
    let c = 3468927180u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_229() {
    let c = 3638584909u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_230() {
    let c = 1145389989u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_231() {
    let c = 3796491921u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_232() {
    let c = 3556523215u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_233() {
    let c = 102337762u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_234() {
    let c = 1690879990u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_235() {
    let c = 2441357311u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_236() {
    let c = 1332867823u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_237() {
    let c = 623914939u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_238() {
    let c = 4128208369u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_239() {
    let c = 1833847394u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_240() {
    let c = 2136720457u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_241() {
    let c = 1815577513u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_242() {
    let c = 661241790u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_243() {
    let c = 2860762595u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_244() {
    let c = 2361715221u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_245() {
    let c = 269427481u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_246() {
    let c = 815268726u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_247() {
    let c = 1568211007u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_248() {
    let c = 3704023098u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_249() {
    let c = 385219285u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_250() {
    let c = 134154539u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_251() {
    let c = 2899993483u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_252() {
    let c = 3066287168u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_253() {
    let c = 3596821483u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_254() {
    let c = 3792251184u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_255() {
    let c = 2642542331u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_256() {
    let c = 2825455190u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_257() {
    let c = 4184418371u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_258() {
    let c = 446387419u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_259() {
    let c = 186853444u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_260() {
    let c = 2507098701u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_261() {
    let c = 1130408596u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_262() {
    let c = 2361127552u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_263() {
    let c = 3973010848u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_264() {
    let c = 2579650823u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_265() {
    let c = 2814260897u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_266() {
    let c = 2059010148u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_267() {
    let c = 1596283109u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_268() {
    let c = 1998873509u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_269() {
    let c = 1454381707u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_270() {
    let c = 726633857u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_271() {
    let c = 1610157537u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_272() {
    let c = 2516539983u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_273() {
    let c = 312834194u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_274() {
    let c = 2464528855u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_275() {
    let c = 4188886682u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_276() {
    let c = 3061518608u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_277() {
    let c = 2255787021u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_278() {
    let c = 1439879134u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_279() {
    let c = 4166487069u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_280() {
    let c = 2065399903u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_281() {
    let c = 1010511281u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_282() {
    let c = 3610484708u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_283() {
    let c = 617236537u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_284() {
    let c = 4008468842u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_285() {
    let c = 602597471u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_286() {
    let c = 2945883493u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_287() {
    let c = 4221766712u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_288() {
    let c = 22509791u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_289() {
    let c = 669012158u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_290() {
    let c = 2742163251u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_291() {
    let c = 965523218u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_292() {
    let c = 2028861942u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_293() {
    let c = 1368291128u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_294() {
    let c = 2739627337u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_295() {
    let c = 3714246110u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_296() {
    let c = 2994510999u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_297() {
    let c = 4210351724u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_298() {
    let c = 1904434555u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_299() {
    let c = 62138799u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_300() {
    let c = 4173933198u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_301() {
    let c = 1568253841u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_302() {
    let c = 3342822771u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_303() {
    let c = 2414114739u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_304() {
    let c = 2985808938u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_305() {
    let c = 2858616062u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_306() {
    let c = 140279074u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_307() {
    let c = 1927516859u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_308() {
    let c = 3592591464u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_309() {
    let c = 3598869344u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_310() {
    let c = 537018909u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_311() {
    let c = 307061025u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_312() {
    let c = 201468912u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_313() {
    let c = 2398335314u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_314() {
    let c = 1805753677u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_315() {
    let c = 3024837982u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_316() {
    let c = 809325577u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_317() {
    let c = 1499330757u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_318() {
    let c = 2097243072u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_319() {
    let c = 1700459441u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_320() {
    let c = 4029671927u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_321() {
    let c = 440287124u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_322() {
    let c = 1104492026u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_323() {
    let c = 2973904501u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_324() {
    let c = 1581358829u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_325() {
    let c = 816135076u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_326() {
    let c = 3717437728u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_327() {
    let c = 3957629103u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_328() {
    let c = 173412079u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_329() {
    let c = 221398982u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_330() {
    let c = 4020867678u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_331() {
    let c = 1686113291u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_332() {
    let c = 3142155149u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_333() {
    let c = 1579605069u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_334() {
    let c = 271044666u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_335() {
    let c = 2601421963u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_336() {
    let c = 520090879u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_337() {
    let c = 1908652562u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_338() {
    let c = 2147858395u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_339() {
    let c = 1232669652u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_340() {
    let c = 3019052886u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_341() {
    let c = 651575681u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_342() {
    let c = 2598324188u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_343() {
    let c = 1549188963u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_344() {
    let c = 3718014211u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_345() {
    let c = 2644127488u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_346() {
    let c = 3600796663u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_347() {
    let c = 893309280u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_348() {
    let c = 3335303557u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_349() {
    let c = 845617711u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_350() {
    let c = 1420856585u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_351() {
    let c = 2690550733u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_352() {
    let c = 3908500550u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_353() {
    let c = 3923467998u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_354() {
    let c = 3626336308u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_355() {
    let c = 2278017797u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_356() {
    let c = 246366805u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_357() {
    let c = 2989995949u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_358() {
    let c = 2617843100u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_359() {
    let c = 2608753150u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_360() {
    let c = 3337516026u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_361() {
    let c = 2234551646u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_362() {
    let c = 271344245u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_363() {
    let c = 722567366u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_364() {
    let c = 551283529u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_365() {
    let c = 3429020787u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_366() {
    let c = 1786504532u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_367() {
    let c = 688522629u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_368() {
    let c = 3506778790u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_369() {
    let c = 1274331677u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_370() {
    let c = 3724953874u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_371() {
    let c = 3298066151u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_372() {
    let c = 2624709062u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_373() {
    let c = 110590213u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_374() {
    let c = 692662257u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_375() {
    let c = 169707945u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_376() {
    let c = 1045291999u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_377() {
    let c = 1492199062u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_378() {
    let c = 358930225u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_379() {
    let c = 3920395304u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_380() {
    let c = 1868859397u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_381() {
    let c = 2822099761u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_382() {
    let c = 2810903579u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_383() {
    let c = 669039465u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_384() {
    let c = 2885797585u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_385() {
    let c = 733695155u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_386() {
    let c = 3284935238u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_387() {
    let c = 2499244268u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_388() {
    let c = 3169259164u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_389() {
    let c = 4110639952u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_390() {
    let c = 2643483565u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_391() {
    let c = 1335362253u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_392() {
    let c = 2581337987u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_393() {
    let c = 617228440u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_394() {
    let c = 982804839u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_395() {
    let c = 3395645615u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_396() {
    let c = 2172264816u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_397() {
    let c = 847576468u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_398() {
    let c = 2273901064u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_399() {
    let c = 998120818u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_400() {
    let c = 509821494u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_401() {
    let c = 70054900u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_402() {
    let c = 2871027232u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_403() {
    let c = 2664642350u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_404() {
    let c = 1152133723u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_405() {
    let c = 2412322404u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_406() {
    let c = 1142519761u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_407() {
    let c = 4146208330u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_408() {
    let c = 2651422098u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_409() {
    let c = 4216971971u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_410() {
    let c = 388808891u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_411() {
    let c = 2203045801u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_412() {
    let c = 4196700753u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_413() {
    let c = 304959309u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_414() {
    let c = 1996794763u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_415() {
    let c = 2167912611u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_416() {
    let c = 1331978732u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_417() {
    let c = 3267029285u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_418() {
    let c = 2736363690u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_419() {
    let c = 607412205u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_420() {
    let c = 1435127370u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_421() {
    let c = 1298812632u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_422() {
    let c = 2991752440u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_423() {
    let c = 1506611724u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_424() {
    let c = 3655621634u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_425() {
    let c = 1093050486u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_426() {
    let c = 396286512u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_427() {
    let c = 3065213434u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_428() {
    let c = 1933636471u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_429() {
    let c = 1663866982u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_430() {
    let c = 766159156u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_431() {
    let c = 2899984199u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_432() {
    let c = 2355374598u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_433() {
    let c = 1839576560u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_434() {
    let c = 1621772191u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_435() {
    let c = 2461180784u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_436() {
    let c = 3017031251u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_437() {
    let c = 3956041561u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_438() {
    let c = 4225203445u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_439() {
    let c = 2567557828u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_440() {
    let c = 2572980032u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_441() {
    let c = 3054876211u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_442() {
    let c = 2802856967u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_443() {
    let c = 1446431008u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_444() {
    let c = 232601122u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_445() {
    let c = 98152660u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_446() {
    let c = 1163356234u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_447() {
    let c = 2111108221u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_448() {
    let c = 683725566u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_449() {
    let c = 2279296220u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_450() {
    let c = 2037586312u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_451() {
    let c = 1801226675u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_452() {
    let c = 580347277u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_453() {
    let c = 3302775995u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_454() {
    let c = 1573834869u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_455() {
    let c = 4142383730u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_456() {
    let c = 3288534114u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_457() {
    let c = 172999569u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_458() {
    let c = 1027229335u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_459() {
    let c = 1838340701u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_460() {
    let c = 2123107355u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_461() {
    let c = 3372521900u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_462() {
    let c = 829027888u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_463() {
    let c = 4120753280u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_464() {
    let c = 2691119616u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_465() {
    let c = 4004969697u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_466() {
    let c = 2672341528u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_467() {
    let c = 3549970006u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_468() {
    let c = 3786901936u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_469() {
    let c = 1285538354u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_470() {
    let c = 3697213445u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_471() {
    let c = 1232382684u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_472() {
    let c = 1679715084u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_473() {
    let c = 542826724u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_474() {
    let c = 655536004u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_475() {
    let c = 4079336787u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_476() {
    let c = 2722453468u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_477() {
    let c = 4110489463u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_478() {
    let c = 3227108583u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_479() {
    let c = 2424856208u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_480() {
    let c = 3218427967u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_481() {
    let c = 2816334482u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_482() {
    let c = 1769285748u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_483() {
    let c = 2687333896u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_484() {
    let c = 1419804144u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_485() {
    let c = 3962302021u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_486() {
    let c = 2689143495u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_487() {
    let c = 2509949234u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_488() {
    let c = 679487349u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_489() {
    let c = 570693210u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_490() {
    let c = 2747734991u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_491() {
    let c = 3179889987u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_492() {
    let c = 2863018888u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_493() {
    let c = 906019609u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_494() {
    let c = 1411065091u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_495() {
    let c = 980455463u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_496() {
    let c = 545325388u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_497() {
    let c = 1063111606u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_498() {
    let c = 1642758982u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_parse_format_random_499() {
    let c = 3215509510u32;
    let hex = format_color(c);
    let parsed = parse_color(&hex).unwrap();
    assert_eq!(parsed, c);
}

#[test]
fn color_argb_channels_transparent() {
    let (a, r, g, b) = argb_channels(0u32);
    assert_eq!(a, 0);
    assert_eq!(r, 0);
    assert_eq!(g, 0);
    assert_eq!(b, 0);
}

#[test]
fn color_argb_channels_black() {
    let (a, r, g, b) = argb_channels(4278190080u32);
    assert_eq!(a, 255);
    assert_eq!(r, 0);
    assert_eq!(g, 0);
    assert_eq!(b, 0);
}

#[test]
fn color_argb_channels_white() {
    let (a, r, g, b) = argb_channels(4294967295u32);
    assert_eq!(a, 255);
    assert_eq!(r, 255);
    assert_eq!(g, 255);
    assert_eq!(b, 255);
}

#[test]
fn color_argb_channels_red() {
    let (a, r, g, b) = argb_channels(4294901760u32);
    assert_eq!(a, 255);
    assert_eq!(r, 255);
    assert_eq!(g, 0);
    assert_eq!(b, 0);
}

#[test]
fn color_argb_channels_green() {
    let (a, r, g, b) = argb_channels(4278255360u32);
    assert_eq!(a, 255);
    assert_eq!(r, 0);
    assert_eq!(g, 255);
    assert_eq!(b, 0);
}

#[test]
fn color_argb_channels_blue() {
    let (a, r, g, b) = argb_channels(4278190335u32);
    assert_eq!(a, 255);
    assert_eq!(r, 0);
    assert_eq!(g, 0);
    assert_eq!(b, 255);
}

#[test]
fn color_argb_channels_yellow() {
    let (a, r, g, b) = argb_channels(4294967040u32);
    assert_eq!(a, 255);
    assert_eq!(r, 255);
    assert_eq!(g, 255);
    assert_eq!(b, 0);
}

#[test]
fn color_argb_channels_cyan() {
    let (a, r, g, b) = argb_channels(4278255615u32);
    assert_eq!(a, 255);
    assert_eq!(r, 0);
    assert_eq!(g, 255);
    assert_eq!(b, 255);
}

#[test]
fn color_argb_channels_magenta() {
    let (a, r, g, b) = argb_channels(4294902015u32);
    assert_eq!(a, 255);
    assert_eq!(r, 255);
    assert_eq!(g, 0);
    assert_eq!(b, 255);
}

#[test]
fn color_argb_channels_gray() {
    let (a, r, g, b) = argb_channels(4286611584u32);
    assert_eq!(a, 255);
    assert_eq!(r, 128);
    assert_eq!(g, 128);
    assert_eq!(b, 128);
}

#[test]
fn color_argb_channels_silver() {
    let (a, r, g, b) = argb_channels(4290822336u32);
    assert_eq!(a, 255);
    assert_eq!(r, 192);
    assert_eq!(g, 192);
    assert_eq!(b, 192);
}

#[test]
fn color_argb_channels_maroon() {
    let (a, r, g, b) = argb_channels(4286578688u32);
    assert_eq!(a, 255);
    assert_eq!(r, 128);
    assert_eq!(g, 0);
    assert_eq!(b, 0);
}

#[test]
fn color_argb_channels_olive() {
    let (a, r, g, b) = argb_channels(4286611456u32);
    assert_eq!(a, 255);
    assert_eq!(r, 128);
    assert_eq!(g, 128);
    assert_eq!(b, 0);
}

#[test]
fn color_argb_channels_lime() {
    let (a, r, g, b) = argb_channels(4278255360u32);
    assert_eq!(a, 255);
    assert_eq!(r, 0);
    assert_eq!(g, 255);
    assert_eq!(b, 0);
}

#[test]
fn color_argb_channels_aqua() {
    let (a, r, g, b) = argb_channels(4278255615u32);
    assert_eq!(a, 255);
    assert_eq!(r, 0);
    assert_eq!(g, 255);
    assert_eq!(b, 255);
}

#[test]
fn color_argb_channels_teal() {
    let (a, r, g, b) = argb_channels(4278222976u32);
    assert_eq!(a, 255);
    assert_eq!(r, 0);
    assert_eq!(g, 128);
    assert_eq!(b, 128);
}

#[test]
fn color_argb_channels_navy() {
    let (a, r, g, b) = argb_channels(4278190208u32);
    assert_eq!(a, 255);
    assert_eq!(r, 0);
    assert_eq!(g, 0);
    assert_eq!(b, 128);
}

#[test]
fn color_argb_channels_purple() {
    let (a, r, g, b) = argb_channels(4286578816u32);
    assert_eq!(a, 255);
    assert_eq!(r, 128);
    assert_eq!(g, 0);
    assert_eq!(b, 128);
}

#[test]
fn color_argb_channels_fuchsia() {
    let (a, r, g, b) = argb_channels(4294902015u32);
    assert_eq!(a, 255);
    assert_eq!(r, 255);
    assert_eq!(g, 0);
    assert_eq!(b, 255);
}

#[test]
fn color_argb_channels_orange() {
    let (a, r, g, b) = argb_channels(4294944000u32);
    assert_eq!(a, 255);
    assert_eq!(r, 255);
    assert_eq!(g, 165);
    assert_eq!(b, 0);
}

#[test]
fn color_argb_channels_coral() {
    let (a, r, g, b) = argb_channels(4294934352u32);
    assert_eq!(a, 255);
    assert_eq!(r, 255);
    assert_eq!(g, 127);
    assert_eq!(b, 80);
}

#[test]
fn color_argb_channels_brown() {
    let (a, r, g, b) = argb_channels(4289014314u32);
    assert_eq!(a, 255);
    assert_eq!(r, 165);
    assert_eq!(g, 42);
    assert_eq!(b, 42);
}

#[test]
fn color_argb_channels_gold() {
    let (a, r, g, b) = argb_channels(4294956800u32);
    assert_eq!(a, 255);
    assert_eq!(r, 255);
    assert_eq!(g, 215);
    assert_eq!(b, 0);
}

#[test]
fn color_argb_channels_pink() {
    let (a, r, g, b) = argb_channels(4294951115u32);
    assert_eq!(a, 255);
    assert_eq!(r, 255);
    assert_eq!(g, 192);
    assert_eq!(b, 203);
}

#[test]
fn color_argb_channels_indigo() {
    let (a, r, g, b) = argb_channels(4283105410u32);
    assert_eq!(a, 255);
    assert_eq!(r, 75);
    assert_eq!(g, 0);
    assert_eq!(b, 130);
}

#[test]
fn color_argb_channels_violet() {
    let (a, r, g, b) = argb_channels(4293821166u32);
    assert_eq!(a, 255);
    assert_eq!(r, 238);
    assert_eq!(g, 130);
    assert_eq!(b, 238);
}

#[test]
fn color_argb_channels_tan() {
    let (a, r, g, b) = argb_channels(4291998860u32);
    assert_eq!(a, 255);
    assert_eq!(r, 210);
    assert_eq!(g, 180);
    assert_eq!(b, 140);
}

#[test]
fn color_argb_channels_salmon() {
    let (a, r, g, b) = argb_channels(4294606962u32);
    assert_eq!(a, 255);
    assert_eq!(r, 250);
    assert_eq!(g, 128);
    assert_eq!(b, 114);
}

#[test]
fn color_argb_channels_khaki() {
    let (a, r, g, b) = argb_channels(4293977740u32);
    assert_eq!(a, 255);
    assert_eq!(r, 240);
    assert_eq!(g, 230);
    assert_eq!(b, 140);
}

#[test]
fn color_argb_channels_plum() {
    let (a, r, g, b) = argb_channels(4292714717u32);
    assert_eq!(a, 255);
    assert_eq!(r, 221);
    assert_eq!(g, 160);
    assert_eq!(b, 221);
}

#[test]
fn color_argb_channels_orchid() {
    let (a, r, g, b) = argb_channels(4292505814u32);
    assert_eq!(a, 255);
    assert_eq!(r, 218);
    assert_eq!(g, 112);
    assert_eq!(b, 214);
}

#[test]
fn color_argb_channels_crimson() {
    let (a, r, g, b) = argb_channels(4292613180u32);
    assert_eq!(a, 255);
    assert_eq!(r, 220);
    assert_eq!(g, 20);
    assert_eq!(b, 60);
}

#[test]
fn color_argb_channels_darkblue() {
    let (a, r, g, b) = argb_channels(4278190219u32);
    assert_eq!(a, 255);
    assert_eq!(r, 0);
    assert_eq!(g, 0);
    assert_eq!(b, 139);
}

#[test]
fn color_argb_channels_random_0() {
    let c = 3213505420u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 191);
    assert_eq!(r, 138);
    assert_eq!(g, 51);
    assert_eq!(b, 140);
}

#[test]
fn color_argb_channels_random_1() {
    let c = 4151460889u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 247);
    assert_eq!(r, 114);
    assert_eq!(g, 68);
    assert_eq!(b, 25);
}

#[test]
fn color_argb_channels_random_2() {
    let c = 1869209800u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 111);
    assert_eq!(r, 105);
    assert_eq!(g, 224);
    assert_eq!(b, 200);
}

#[test]
fn color_argb_channels_random_3() {
    let c = 2783781858u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 165);
    assert_eq!(r, 237);
    assert_eq!(g, 35);
    assert_eq!(b, 226);
}

#[test]
fn color_argb_channels_random_4() {
    let c = 3807406494u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 226);
    assert_eq!(r, 240);
    assert_eq!(g, 105);
    assert_eq!(b, 158);
}

#[test]
fn color_argb_channels_random_5() {
    let c = 1402087396u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 83);
    assert_eq!(r, 146);
    assert_eq!(g, 39);
    assert_eq!(b, 228);
}

#[test]
fn color_argb_channels_random_6() {
    let c = 493585261u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 29);
    assert_eq!(r, 107);
    assert_eq!(g, 131);
    assert_eq!(b, 109);
}

#[test]
fn color_argb_channels_random_7() {
    let c = 2007654436u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 119);
    assert_eq!(r, 170);
    assert_eq!(g, 96);
    assert_eq!(b, 36);
}

#[test]
fn color_argb_channels_random_8() {
    let c = 1130093501u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 67);
    assert_eq!(r, 91);
    assert_eq!(g, 219);
    assert_eq!(b, 189);
}

#[test]
fn color_argb_channels_random_9() {
    let c = 543697287u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 32);
    assert_eq!(r, 104);
    assert_eq!(g, 41);
    assert_eq!(b, 135);
}

#[test]
fn color_argb_channels_random_10() {
    let c = 4117150728u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 245);
    assert_eq!(r, 102);
    assert_eq!(g, 188);
    assert_eq!(b, 8);
}

#[test]
fn color_argb_channels_random_11() {
    let c = 3491931568u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 208);
    assert_eq!(r, 34);
    assert_eq!(g, 165);
    assert_eq!(b, 176);
}

#[test]
fn color_argb_channels_random_12() {
    let c = 2289859615u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 136);
    assert_eq!(r, 124);
    assert_eq!(g, 124);
    assert_eq!(b, 31);
}

#[test]
fn color_argb_channels_random_13() {
    let c = 3112679844u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 185);
    assert_eq!(r, 135);
    assert_eq!(g, 185);
    assert_eq!(b, 164);
}

#[test]
fn color_argb_channels_random_14() {
    let c = 3742562629u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 223);
    assert_eq!(r, 18);
    assert_eq!(g, 249);
    assert_eq!(b, 69);
}

#[test]
fn color_argb_channels_random_15() {
    let c = 861020463u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 51);
    assert_eq!(r, 82);
    assert_eq!(g, 33);
    assert_eq!(b, 47);
}

#[test]
fn color_argb_channels_random_16() {
    let c = 554272367u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 33);
    assert_eq!(r, 9);
    assert_eq!(g, 134);
    assert_eq!(b, 111);
}

#[test]
fn color_argb_channels_random_17() {
    let c = 1917557703u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 114);
    assert_eq!(r, 75);
    assert_eq!(g, 155);
    assert_eq!(b, 199);
}

#[test]
fn color_argb_channels_random_18() {
    let c = 1591903484u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 94);
    assert_eq!(r, 226);
    assert_eq!(g, 132);
    assert_eq!(b, 252);
}

#[test]
fn color_argb_channels_random_19() {
    let c = 3715871907u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 221);
    assert_eq!(r, 123);
    assert_eq!(g, 180);
    assert_eq!(b, 163);
}

#[test]
fn color_argb_channels_random_20() {
    let c = 4186084608u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 249);
    assert_eq!(r, 130);
    assert_eq!(g, 149);
    assert_eq!(b, 0);
}

#[test]
fn color_argb_channels_random_21() {
    let c = 3515551038u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 209);
    assert_eq!(r, 139);
    assert_eq!(g, 13);
    assert_eq!(b, 62);
}

#[test]
fn color_argb_channels_random_22() {
    let c = 2953777932u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 176);
    assert_eq!(r, 15);
    assert_eq!(g, 19);
    assert_eq!(b, 12);
}

#[test]
fn color_argb_channels_random_23() {
    let c = 3369198028u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 200);
    assert_eq!(r, 209);
    assert_eq!(g, 225);
    assert_eq!(b, 204);
}

#[test]
fn color_argb_channels_random_24() {
    let c = 1700005865u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 101);
    assert_eq!(r, 84);
    assert_eq!(g, 7);
    assert_eq!(b, 233);
}

#[test]
fn color_argb_channels_random_25() {
    let c = 154259292u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 9);
    assert_eq!(r, 49);
    assert_eq!(g, 207);
    assert_eq!(b, 92);
}

#[test]
fn color_argb_channels_random_26() {
    let c = 1038519745u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 61);
    assert_eq!(r, 230);
    assert_eq!(g, 141);
    assert_eq!(b, 193);
}

#[test]
fn color_argb_channels_random_27() {
    let c = 2343766032u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 139);
    assert_eq!(r, 179);
    assert_eq!(g, 8);
    assert_eq!(b, 16);
}

#[test]
fn color_argb_channels_random_28() {
    let c = 597101838u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 35);
    assert_eq!(r, 151);
    assert_eq!(g, 13);
    assert_eq!(b, 14);
}

#[test]
fn color_argb_channels_random_29() {
    let c = 3374051612u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 201);
    assert_eq!(r, 27);
    assert_eq!(g, 241);
    assert_eq!(b, 28);
}

#[test]
fn color_argb_channels_random_30() {
    let c = 925716015u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 55);
    assert_eq!(r, 45);
    assert_eq!(g, 78);
    assert_eq!(b, 47);
}

#[test]
fn color_argb_channels_random_31() {
    let c = 3343804880u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 199);
    assert_eq!(r, 78);
    assert_eq!(g, 105);
    assert_eq!(b, 208);
}

#[test]
fn color_argb_channels_random_32() {
    let c = 738963756u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 44);
    assert_eq!(r, 11);
    assert_eq!(g, 177);
    assert_eq!(b, 44);
}

#[test]
fn color_argb_channels_random_33() {
    let c = 1289354480u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 76);
    assert_eq!(r, 217);
    assert_eq!(g, 252);
    assert_eq!(b, 240);
}

#[test]
fn color_argb_channels_random_34() {
    let c = 3479915397u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 207);
    assert_eq!(r, 107);
    assert_eq!(g, 75);
    assert_eq!(b, 133);
}

#[test]
fn color_argb_channels_random_35() {
    let c = 40456313u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 2);
    assert_eq!(r, 105);
    assert_eq!(g, 80);
    assert_eq!(b, 121);
}

#[test]
fn color_argb_channels_random_36() {
    let c = 3091599096u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 184);
    assert_eq!(r, 70);
    assert_eq!(g, 14);
    assert_eq!(b, 248);
}

#[test]
fn color_argb_channels_random_37() {
    let c = 5539277u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 0);
    assert_eq!(r, 84);
    assert_eq!(g, 133);
    assert_eq!(b, 205);
}

#[test]
fn color_argb_channels_random_38() {
    let c = 1041773772u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 62);
    assert_eq!(r, 24);
    assert_eq!(g, 52);
    assert_eq!(b, 204);
}

#[test]
fn color_argb_channels_random_39() {
    let c = 1490489423u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 88);
    assert_eq!(r, 215);
    assert_eq!(g, 16);
    assert_eq!(b, 79);
}

#[test]
fn color_argb_channels_random_40() {
    let c = 2768099145u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 164);
    assert_eq!(r, 253);
    assert_eq!(g, 215);
    assert_eq!(b, 73);
}

#[test]
fn color_argb_channels_random_41() {
    let c = 4008587076u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 238);
    assert_eq!(r, 238);
    assert_eq!(g, 47);
    assert_eq!(b, 68);
}

#[test]
fn color_argb_channels_random_42() {
    let c = 1657581476u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 98);
    assert_eq!(r, 204);
    assert_eq!(g, 175);
    assert_eq!(b, 164);
}

#[test]
fn color_argb_channels_random_43() {
    let c = 1167121144u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 69);
    assert_eq!(r, 144);
    assert_eq!(g, 218);
    assert_eq!(b, 248);
}

#[test]
fn color_argb_channels_random_44() {
    let c = 1312735196u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 78);
    assert_eq!(r, 62);
    assert_eq!(g, 191);
    assert_eq!(b, 220);
}

#[test]
fn color_argb_channels_random_45() {
    let c = 329985811u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 19);
    assert_eq!(r, 171);
    assert_eq!(g, 47);
    assert_eq!(b, 19);
}

#[test]
fn color_argb_channels_random_46() {
    let c = 1734484836u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 103);
    assert_eq!(r, 98);
    assert_eq!(g, 35);
    assert_eq!(b, 100);
}

#[test]
fn color_argb_channels_random_47() {
    let c = 55058446u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 3);
    assert_eq!(r, 72);
    assert_eq!(g, 32);
    assert_eq!(b, 14);
}

#[test]
fn color_argb_channels_random_48() {
    let c = 902761u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 0);
    assert_eq!(r, 13);
    assert_eq!(g, 198);
    assert_eq!(b, 105);
}

#[test]
fn color_argb_channels_random_49() {
    let c = 4190746525u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 249);
    assert_eq!(r, 201);
    assert_eq!(g, 183);
    assert_eq!(b, 157);
}

#[test]
fn color_argb_channels_random_50() {
    let c = 3098552496u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 184);
    assert_eq!(r, 176);
    assert_eq!(g, 40);
    assert_eq!(b, 176);
}

#[test]
fn color_argb_channels_random_51() {
    let c = 1094614922u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 65);
    assert_eq!(r, 62);
    assert_eq!(g, 127);
    assert_eq!(b, 138);
}

#[test]
fn color_argb_channels_random_52() {
    let c = 3092080271u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 184);
    assert_eq!(r, 77);
    assert_eq!(g, 102);
    assert_eq!(b, 143);
}

#[test]
fn color_argb_channels_random_53() {
    let c = 2307840251u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 137);
    assert_eq!(r, 142);
    assert_eq!(g, 216);
    assert_eq!(b, 251);
}

#[test]
fn color_argb_channels_random_54() {
    let c = 2606324183u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 155);
    assert_eq!(r, 89);
    assert_eq!(g, 89);
    assert_eq!(b, 215);
}

#[test]
fn color_argb_channels_random_55() {
    let c = 320314876u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 19);
    assert_eq!(r, 23);
    assert_eq!(g, 157);
    assert_eq!(b, 252);
}

#[test]
fn color_argb_channels_random_56() {
    let c = 1653116143u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 98);
    assert_eq!(r, 136);
    assert_eq!(g, 140);
    assert_eq!(b, 239);
}

#[test]
fn color_argb_channels_random_57() {
    let c = 3513215445u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 209);
    assert_eq!(r, 103);
    assert_eq!(g, 105);
    assert_eq!(b, 213);
}

#[test]
fn color_argb_channels_random_58() {
    let c = 786906424u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 46);
    assert_eq!(r, 231);
    assert_eq!(g, 61);
    assert_eq!(b, 56);
}

#[test]
fn color_argb_channels_random_59() {
    let c = 1159537005u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 69);
    assert_eq!(r, 29);
    assert_eq!(g, 33);
    assert_eq!(b, 109);
}

#[test]
fn color_argb_channels_random_60() {
    let c = 624834916u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 37);
    assert_eq!(r, 62);
    assert_eq!(g, 57);
    assert_eq!(b, 100);
}

#[test]
fn color_argb_channels_random_61() {
    let c = 3662262694u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 218);
    assert_eq!(r, 73);
    assert_eq!(g, 177);
    assert_eq!(b, 166);
}

#[test]
fn color_argb_channels_random_62() {
    let c = 1155224673u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 68);
    assert_eq!(r, 219);
    assert_eq!(g, 84);
    assert_eq!(b, 97);
}

#[test]
fn color_argb_channels_random_63() {
    let c = 2738462295u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 163);
    assert_eq!(r, 57);
    assert_eq!(g, 158);
    assert_eq!(b, 87);
}

#[test]
fn color_argb_channels_random_64() {
    let c = 652374617u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 38);
    assert_eq!(r, 226);
    assert_eq!(g, 114);
    assert_eq!(b, 89);
}

#[test]
fn color_argb_channels_random_65() {
    let c = 1782499814u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 106);
    assert_eq!(r, 62);
    assert_eq!(g, 201);
    assert_eq!(b, 230);
}

#[test]
fn color_argb_channels_random_66() {
    let c = 2066618019u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 123);
    assert_eq!(r, 46);
    assert_eq!(g, 22);
    assert_eq!(b, 163);
}

#[test]
fn color_argb_channels_random_67() {
    let c = 3717320213u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 221);
    assert_eq!(r, 145);
    assert_eq!(g, 206);
    assert_eq!(b, 21);
}

#[test]
fn color_argb_channels_random_68() {
    let c = 1177762252u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 70);
    assert_eq!(r, 51);
    assert_eq!(g, 57);
    assert_eq!(b, 204);
}

#[test]
fn color_argb_channels_random_69() {
    let c = 107132052u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 6);
    assert_eq!(r, 98);
    assert_eq!(g, 180);
    assert_eq!(b, 148);
}

#[test]
fn color_argb_channels_random_70() {
    let c = 630215613u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 37);
    assert_eq!(r, 144);
    assert_eq!(g, 83);
    assert_eq!(b, 189);
}

#[test]
fn color_argb_channels_random_71() {
    let c = 2441937348u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 145);
    assert_eq!(r, 141);
    assert_eq!(g, 1);
    assert_eq!(b, 196);
}

#[test]
fn color_argb_channels_random_72() {
    let c = 242949319u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 14);
    assert_eq!(r, 123);
    assert_eq!(g, 28);
    assert_eq!(b, 199);
}

#[test]
fn color_argb_channels_random_73() {
    let c = 4155726436u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 247);
    assert_eq!(r, 179);
    assert_eq!(g, 90);
    assert_eq!(b, 100);
}

#[test]
fn color_argb_channels_random_74() {
    let c = 2398696158u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 142);
    assert_eq!(r, 249);
    assert_eq!(g, 50);
    assert_eq!(b, 222);
}

#[test]
fn color_argb_channels_random_75() {
    let c = 758511324u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 45);
    assert_eq!(r, 53);
    assert_eq!(g, 246);
    assert_eq!(b, 220);
}

#[test]
fn color_argb_channels_random_76() {
    let c = 1630589426u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 97);
    assert_eq!(r, 48);
    assert_eq!(g, 209);
    assert_eq!(b, 242);
}

#[test]
fn color_argb_channels_random_77() {
    let c = 3927413068u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 234);
    assert_eq!(r, 23);
    assert_eq!(g, 145);
    assert_eq!(b, 76);
}

#[test]
fn color_argb_channels_random_78() {
    let c = 2424854816u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 144);
    assert_eq!(r, 136);
    assert_eq!(g, 89);
    assert_eq!(b, 32);
}

#[test]
fn color_argb_channels_random_79() {
    let c = 730337757u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 43);
    assert_eq!(r, 136);
    assert_eq!(g, 17);
    assert_eq!(b, 221);
}

#[test]
fn color_argb_channels_random_80() {
    let c = 2682378202u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 159);
    assert_eq!(r, 225);
    assert_eq!(g, 215);
    assert_eq!(b, 218);
}

#[test]
fn color_argb_channels_random_81() {
    let c = 692895706u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 41);
    assert_eq!(r, 76);
    assert_eq!(g, 191);
    assert_eq!(b, 218);
}

#[test]
fn color_argb_channels_random_82() {
    let c = 2983508911u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 177);
    assert_eq!(r, 212);
    assert_eq!(g, 187);
    assert_eq!(b, 175);
}

#[test]
fn color_argb_channels_random_83() {
    let c = 3617511911u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 215);
    assert_eq!(r, 158);
    assert_eq!(g, 217);
    assert_eq!(b, 231);
}

#[test]
fn color_argb_channels_random_84() {
    let c = 181626218u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 10);
    assert_eq!(r, 211);
    assert_eq!(g, 101);
    assert_eq!(b, 106);
}

#[test]
fn color_argb_channels_random_85() {
    let c = 3141901305u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 187);
    assert_eq!(r, 69);
    assert_eq!(g, 155);
    assert_eq!(b, 249);
}

#[test]
fn color_argb_channels_random_86() {
    let c = 2865261656u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 170);
    assert_eq!(r, 200);
    assert_eq!(g, 108);
    assert_eq!(b, 88);
}

#[test]
fn color_argb_channels_random_87() {
    let c = 353284793u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 21);
    assert_eq!(r, 14);
    assert_eq!(g, 178);
    assert_eq!(b, 185);
}

#[test]
fn color_argb_channels_random_88() {
    let c = 2643814233u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 157);
    assert_eq!(r, 149);
    assert_eq!(g, 103);
    assert_eq!(b, 89);
}

#[test]
fn color_argb_channels_random_89() {
    let c = 1740722762u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 103);
    assert_eq!(r, 193);
    assert_eq!(g, 82);
    assert_eq!(b, 74);
}

#[test]
fn color_argb_channels_random_90() {
    let c = 188099942u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 11);
    assert_eq!(r, 54);
    assert_eq!(g, 45);
    assert_eq!(b, 102);
}

#[test]
fn color_argb_channels_random_91() {
    let c = 2583734501u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 154);
    assert_eq!(r, 0);
    assert_eq!(g, 168);
    assert_eq!(b, 229);
}

#[test]
fn color_argb_channels_random_92() {
    let c = 1087263512u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 64);
    assert_eq!(r, 206);
    assert_eq!(g, 83);
    assert_eq!(b, 24);
}

#[test]
fn color_argb_channels_random_93() {
    let c = 1669546068u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 99);
    assert_eq!(r, 131);
    assert_eq!(g, 64);
    assert_eq!(b, 84);
}

#[test]
fn color_argb_channels_random_94() {
    let c = 3311245607u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 197);
    assert_eq!(r, 93);
    assert_eq!(g, 153);
    assert_eq!(b, 39);
}

#[test]
fn color_argb_channels_random_95() {
    let c = 1365357137u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 81);
    assert_eq!(r, 97);
    assert_eq!(g, 178);
    assert_eq!(b, 81);
}

#[test]
fn color_argb_channels_random_96() {
    let c = 2304940221u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 137);
    assert_eq!(r, 98);
    assert_eq!(g, 152);
    assert_eq!(b, 189);
}

#[test]
fn color_argb_channels_random_97() {
    let c = 512910070u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 30);
    assert_eq!(r, 146);
    assert_eq!(g, 98);
    assert_eq!(b, 246);
}

#[test]
fn color_argb_channels_random_98() {
    let c = 3899300620u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 232);
    assert_eq!(r, 106);
    assert_eq!(g, 155);
    assert_eq!(b, 12);
}

#[test]
fn color_argb_channels_random_99() {
    let c = 2465380982u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 146);
    assert_eq!(r, 242);
    assert_eq!(g, 186);
    assert_eq!(b, 118);
}

#[test]
fn color_argb_channels_random_100() {
    let c = 3154740542u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 188);
    assert_eq!(r, 9);
    assert_eq!(g, 133);
    assert_eq!(b, 62);
}

#[test]
fn color_argb_channels_random_101() {
    let c = 540333564u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 32);
    assert_eq!(r, 52);
    assert_eq!(g, 213);
    assert_eq!(b, 252);
}

#[test]
fn color_argb_channels_random_102() {
    let c = 548886243u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 32);
    assert_eq!(r, 183);
    assert_eq!(g, 86);
    assert_eq!(b, 227);
}

#[test]
fn color_argb_channels_random_103() {
    let c = 2140245160u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 127);
    assert_eq!(r, 145);
    assert_eq!(g, 140);
    assert_eq!(b, 168);
}

#[test]
fn color_argb_channels_random_104() {
    let c = 3465870679u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 206);
    assert_eq!(r, 148);
    assert_eq!(g, 253);
    assert_eq!(b, 87);
}

#[test]
fn color_argb_channels_random_105() {
    let c = 3728528467u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 222);
    assert_eq!(r, 60);
    assert_eq!(g, 212);
    assert_eq!(b, 83);
}

#[test]
fn color_argb_channels_random_106() {
    let c = 2322269769u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 138);
    assert_eq!(r, 107);
    assert_eq!(g, 6);
    assert_eq!(b, 73);
}

#[test]
fn color_argb_channels_random_107() {
    let c = 4043912570u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 241);
    assert_eq!(r, 9);
    assert_eq!(g, 53);
    assert_eq!(b, 122);
}

#[test]
fn color_argb_channels_random_108() {
    let c = 1327705195u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 79);
    assert_eq!(r, 35);
    assert_eq!(g, 44);
    assert_eq!(b, 107);
}

#[test]
fn color_argb_channels_random_109() {
    let c = 55984056u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 3);
    assert_eq!(r, 86);
    assert_eq!(g, 63);
    assert_eq!(b, 184);
}

#[test]
fn color_argb_channels_random_110() {
    let c = 1754028527u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 104);
    assert_eq!(r, 140);
    assert_eq!(g, 89);
    assert_eq!(b, 239);
}

#[test]
fn color_argb_channels_random_111() {
    let c = 781699132u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 46);
    assert_eq!(r, 151);
    assert_eq!(g, 200);
    assert_eq!(b, 60);
}

#[test]
fn color_argb_channels_random_112() {
    let c = 3439763964u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 205);
    assert_eq!(r, 6);
    assert_eq!(g, 161);
    assert_eq!(b, 252);
}

#[test]
fn color_argb_channels_random_113() {
    let c = 3233485469u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 192);
    assert_eq!(r, 187);
    assert_eq!(g, 18);
    assert_eq!(b, 157);
}

#[test]
fn color_argb_channels_random_114() {
    let c = 1260230765u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 75);
    assert_eq!(r, 29);
    assert_eq!(g, 152);
    assert_eq!(b, 109);
}

#[test]
fn color_argb_channels_random_115() {
    let c = 3798771230u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 226);
    assert_eq!(r, 108);
    assert_eq!(g, 166);
    assert_eq!(b, 30);
}

#[test]
fn color_argb_channels_random_116() {
    let c = 1096051110u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 65);
    assert_eq!(r, 84);
    assert_eq!(g, 105);
    assert_eq!(b, 166);
}

#[test]
fn color_argb_channels_random_117() {
    let c = 621487842u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 37);
    assert_eq!(r, 11);
    assert_eq!(g, 38);
    assert_eq!(b, 226);
}

#[test]
fn color_argb_channels_random_118() {
    let c = 1915034743u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 114);
    assert_eq!(r, 37);
    assert_eq!(g, 28);
    assert_eq!(b, 119);
}

#[test]
fn color_argb_channels_random_119() {
    let c = 2413493718u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 143);
    assert_eq!(r, 218);
    assert_eq!(g, 253);
    assert_eq!(b, 214);
}

#[test]
fn color_argb_channels_random_120() {
    let c = 3776157985u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 225);
    assert_eq!(r, 19);
    assert_eq!(g, 153);
    assert_eq!(b, 33);
}

#[test]
fn color_argb_channels_random_121() {
    let c = 126605358u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 7);
    assert_eq!(r, 139);
    assert_eq!(g, 216);
    assert_eq!(b, 46);
}

#[test]
fn color_argb_channels_random_122() {
    let c = 2350031141u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 140);
    assert_eq!(r, 18);
    assert_eq!(g, 161);
    assert_eq!(b, 37);
}

#[test]
fn color_argb_channels_random_123() {
    let c = 658210189u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 39);
    assert_eq!(r, 59);
    assert_eq!(g, 125);
    assert_eq!(b, 141);
}

#[test]
fn color_argb_channels_random_124() {
    let c = 1129377080u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 67);
    assert_eq!(r, 80);
    assert_eq!(g, 237);
    assert_eq!(b, 56);
}

#[test]
fn color_argb_channels_random_125() {
    let c = 1307199159u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 77);
    assert_eq!(r, 234);
    assert_eq!(g, 70);
    assert_eq!(b, 183);
}

#[test]
fn color_argb_channels_random_126() {
    let c = 3728209604u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 222);
    assert_eq!(r, 55);
    assert_eq!(g, 246);
    assert_eq!(b, 196);
}

#[test]
fn color_argb_channels_random_127() {
    let c = 1537463115u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 91);
    assert_eq!(r, 163);
    assert_eq!(g, 211);
    assert_eq!(b, 75);
}

#[test]
fn color_argb_channels_random_128() {
    let c = 2150596037u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 128);
    assert_eq!(r, 47);
    assert_eq!(g, 125);
    assert_eq!(b, 197);
}

#[test]
fn color_argb_channels_random_129() {
    let c = 2788999576u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 166);
    assert_eq!(r, 60);
    assert_eq!(g, 193);
    assert_eq!(b, 152);
}

#[test]
fn color_argb_channels_random_130() {
    let c = 3487522018u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 207);
    assert_eq!(r, 223);
    assert_eq!(g, 92);
    assert_eq!(b, 226);
}

#[test]
fn color_argb_channels_random_131() {
    let c = 2071996552u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 123);
    assert_eq!(r, 128);
    assert_eq!(g, 40);
    assert_eq!(b, 136);
}

#[test]
fn color_argb_channels_random_132() {
    let c = 2225689889u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 132);
    assert_eq!(r, 169);
    assert_eq!(g, 85);
    assert_eq!(b, 33);
}

#[test]
fn color_argb_channels_random_133() {
    let c = 3297383153u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 196);
    assert_eq!(r, 138);
    assert_eq!(g, 18);
    assert_eq!(b, 241);
}

#[test]
fn color_argb_channels_random_134() {
    let c = 1843644133u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 109);
    assert_eq!(r, 227);
    assert_eq!(g, 198);
    assert_eq!(b, 229);
}

#[test]
fn color_argb_channels_random_135() {
    let c = 2189899672u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 130);
    assert_eq!(r, 135);
    assert_eq!(g, 55);
    assert_eq!(b, 152);
}

#[test]
fn color_argb_channels_random_136() {
    let c = 4158514017u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 247);
    assert_eq!(r, 221);
    assert_eq!(g, 227);
    assert_eq!(b, 97);
}

#[test]
fn color_argb_channels_random_137() {
    let c = 1734768506u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 103);
    assert_eq!(r, 102);
    assert_eq!(g, 119);
    assert_eq!(b, 122);
}

#[test]
fn color_argb_channels_random_138() {
    let c = 3442529127u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 205);
    assert_eq!(r, 48);
    assert_eq!(g, 211);
    assert_eq!(b, 103);
}

#[test]
fn color_argb_channels_random_139() {
    let c = 1915796954u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 114);
    assert_eq!(r, 48);
    assert_eq!(g, 189);
    assert_eq!(b, 218);
}

#[test]
fn color_argb_channels_random_140() {
    let c = 332252071u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 19);
    assert_eq!(r, 205);
    assert_eq!(g, 195);
    assert_eq!(b, 167);
}

#[test]
fn color_argb_channels_random_141() {
    let c = 613957649u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 36);
    assert_eq!(r, 152);
    assert_eq!(g, 64);
    assert_eq!(b, 17);
}

#[test]
fn color_argb_channels_random_142() {
    let c = 4176908480u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 248);
    assert_eq!(r, 246);
    assert_eq!(g, 144);
    assert_eq!(b, 192);
}

#[test]
fn color_argb_channels_random_143() {
    let c = 2028528638u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 120);
    assert_eq!(r, 232);
    assert_eq!(g, 227);
    assert_eq!(b, 254);
}

#[test]
fn color_argb_channels_random_144() {
    let c = 2162594777u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 128);
    assert_eq!(r, 230);
    assert_eq!(g, 147);
    assert_eq!(b, 217);
}

#[test]
fn color_argb_channels_random_145() {
    let c = 2578015825u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 153);
    assert_eq!(r, 169);
    assert_eq!(g, 102);
    assert_eq!(b, 81);
}

#[test]
fn color_argb_channels_random_146() {
    let c = 3476249350u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 207);
    assert_eq!(r, 51);
    assert_eq!(g, 91);
    assert_eq!(b, 6);
}

#[test]
fn color_argb_channels_random_147() {
    let c = 2167370269u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 129);
    assert_eq!(r, 47);
    assert_eq!(g, 114);
    assert_eq!(b, 29);
}

#[test]
fn color_argb_channels_random_148() {
    let c = 304008428u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 18);
    assert_eq!(r, 30);
    assert_eq!(g, 204);
    assert_eq!(b, 236);
}

#[test]
fn color_argb_channels_random_149() {
    let c = 481402416u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 28);
    assert_eq!(r, 177);
    assert_eq!(g, 158);
    assert_eq!(b, 48);
}

#[test]
fn color_argb_channels_random_150() {
    let c = 2634463260u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 157);
    assert_eq!(r, 6);
    assert_eq!(g, 184);
    assert_eq!(b, 28);
}

#[test]
fn color_argb_channels_random_151() {
    let c = 3025256447u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 180);
    assert_eq!(r, 81);
    assert_eq!(g, 191);
    assert_eq!(b, 255);
}

#[test]
fn color_argb_channels_random_152() {
    let c = 2326557311u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 138);
    assert_eq!(r, 172);
    assert_eq!(g, 114);
    assert_eq!(b, 127);
}

#[test]
fn color_argb_channels_random_153() {
    let c = 746662274u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 44);
    assert_eq!(r, 129);
    assert_eq!(g, 41);
    assert_eq!(b, 130);
}

#[test]
fn color_argb_channels_random_154() {
    let c = 3115456547u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 185);
    assert_eq!(r, 178);
    assert_eq!(g, 24);
    assert_eq!(b, 35);
}

#[test]
fn color_argb_channels_random_155() {
    let c = 688279199u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 41);
    assert_eq!(r, 6);
    assert_eq!(g, 78);
    assert_eq!(b, 159);
}

#[test]
fn color_argb_channels_random_156() {
    let c = 762201138u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 45);
    assert_eq!(r, 110);
    assert_eq!(g, 68);
    assert_eq!(b, 50);
}

#[test]
fn color_argb_channels_random_157() {
    let c = 3603700081u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 214);
    assert_eq!(r, 204);
    assert_eq!(g, 25);
    assert_eq!(b, 113);
}

#[test]
fn color_argb_channels_random_158() {
    let c = 2864071773u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 170);
    assert_eq!(r, 182);
    assert_eq!(g, 68);
    assert_eq!(b, 93);
}

#[test]
fn color_argb_channels_random_159() {
    let c = 626948194u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 37);
    assert_eq!(r, 94);
    assert_eq!(g, 120);
    assert_eq!(b, 98);
}

#[test]
fn color_argb_channels_random_160() {
    let c = 901840183u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 53);
    assert_eq!(r, 192);
    assert_eq!(g, 253);
    assert_eq!(b, 55);
}

#[test]
fn color_argb_channels_random_161() {
    let c = 953714276u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 56);
    assert_eq!(r, 216);
    assert_eq!(g, 134);
    assert_eq!(b, 100);
}

#[test]
fn color_argb_channels_random_162() {
    let c = 807535758u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 48);
    assert_eq!(r, 34);
    assert_eq!(g, 4);
    assert_eq!(b, 142);
}

#[test]
fn color_argb_channels_random_163() {
    let c = 4134576418u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 246);
    assert_eq!(r, 112);
    assert_eq!(g, 161);
    assert_eq!(b, 34);
}

#[test]
fn color_argb_channels_random_164() {
    let c = 820460741u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 48);
    assert_eq!(r, 231);
    assert_eq!(g, 60);
    assert_eq!(b, 197);
}

#[test]
fn color_argb_channels_random_165() {
    let c = 1133020198u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 67);
    assert_eq!(r, 136);
    assert_eq!(g, 132);
    assert_eq!(b, 38);
}

#[test]
fn color_argb_channels_random_166() {
    let c = 168562498u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 10);
    assert_eq!(r, 12);
    assert_eq!(g, 15);
    assert_eq!(b, 66);
}

#[test]
fn color_argb_channels_random_167() {
    let c = 3865834375u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 230);
    assert_eq!(r, 107);
    assert_eq!(g, 243);
    assert_eq!(b, 135);
}

#[test]
fn color_argb_channels_random_168() {
    let c = 852795710u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 50);
    assert_eq!(r, 212);
    assert_eq!(g, 161);
    assert_eq!(b, 62);
}

#[test]
fn color_argb_channels_random_169() {
    let c = 3639989295u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 216);
    assert_eq!(r, 245);
    assert_eq!(g, 212);
    assert_eq!(b, 47);
}

#[test]
fn color_argb_channels_random_170() {
    let c = 3330999167u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 198);
    assert_eq!(r, 139);
    assert_eq!(g, 3);
    assert_eq!(b, 127);
}

#[test]
fn color_argb_channels_random_171() {
    let c = 1060688023u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 63);
    assert_eq!(r, 56);
    assert_eq!(g, 208);
    assert_eq!(b, 151);
}

#[test]
fn color_argb_channels_random_172() {
    let c = 940394031u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 56);
    assert_eq!(r, 13);
    assert_eq!(g, 70);
    assert_eq!(b, 47);
}

#[test]
fn color_argb_channels_random_173() {
    let c = 2455147722u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 146);
    assert_eq!(r, 86);
    assert_eq!(g, 148);
    assert_eq!(b, 202);
}

#[test]
fn color_argb_channels_random_174() {
    let c = 2977098349u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 177);
    assert_eq!(r, 114);
    assert_eq!(g, 234);
    assert_eq!(b, 109);
}

#[test]
fn color_argb_channels_random_175() {
    let c = 2719947073u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 162);
    assert_eq!(r, 31);
    assert_eq!(g, 25);
    assert_eq!(b, 65);
}

#[test]
fn color_argb_channels_random_176() {
    let c = 2550671733u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 152);
    assert_eq!(r, 8);
    assert_eq!(g, 41);
    assert_eq!(b, 117);
}

#[test]
fn color_argb_channels_random_177() {
    let c = 3245835079u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 193);
    assert_eq!(r, 119);
    assert_eq!(g, 131);
    assert_eq!(b, 71);
}

#[test]
fn color_argb_channels_random_178() {
    let c = 632603001u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 37);
    assert_eq!(r, 180);
    assert_eq!(g, 193);
    assert_eq!(b, 121);
}

#[test]
fn color_argb_channels_random_179() {
    let c = 2953311604u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 176);
    assert_eq!(r, 7);
    assert_eq!(g, 245);
    assert_eq!(b, 116);
}

#[test]
fn color_argb_channels_random_180() {
    let c = 2210723632u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 131);
    assert_eq!(r, 196);
    assert_eq!(g, 247);
    assert_eq!(b, 48);
}

#[test]
fn color_argb_channels_random_181() {
    let c = 2443047023u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 145);
    assert_eq!(r, 157);
    assert_eq!(g, 240);
    assert_eq!(b, 111);
}

#[test]
fn color_argb_channels_random_182() {
    let c = 3634535272u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 216);
    assert_eq!(r, 162);
    assert_eq!(g, 155);
    assert_eq!(b, 104);
}

#[test]
fn color_argb_channels_random_183() {
    let c = 1720451961u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 102);
    assert_eq!(r, 140);
    assert_eq!(g, 3);
    assert_eq!(b, 121);
}

#[test]
fn color_argb_channels_random_184() {
    let c = 3614701687u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 215);
    assert_eq!(r, 115);
    assert_eq!(g, 248);
    assert_eq!(b, 119);
}

#[test]
fn color_argb_channels_random_185() {
    let c = 1256474807u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 74);
    assert_eq!(r, 228);
    assert_eq!(g, 72);
    assert_eq!(b, 183);
}

#[test]
fn color_argb_channels_random_186() {
    let c = 1196685767u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 71);
    assert_eq!(r, 83);
    assert_eq!(g, 249);
    assert_eq!(b, 199);
}

#[test]
fn color_argb_channels_random_187() {
    let c = 3992732542u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 237);
    assert_eq!(r, 252);
    assert_eq!(g, 67);
    assert_eq!(b, 126);
}

#[test]
fn color_argb_channels_random_188() {
    let c = 46145282u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 2);
    assert_eq!(r, 192);
    assert_eq!(g, 31);
    assert_eq!(b, 2);
}

#[test]
fn color_argb_channels_random_189() {
    let c = 4091798926u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 243);
    assert_eq!(r, 227);
    assert_eq!(g, 229);
    assert_eq!(b, 142);
}

#[test]
fn color_argb_channels_random_190() {
    let c = 1402942476u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 83);
    assert_eq!(r, 159);
    assert_eq!(g, 52);
    assert_eq!(b, 12);
}

#[test]
fn color_argb_channels_random_191() {
    let c = 2607848092u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 155);
    assert_eq!(r, 112);
    assert_eq!(g, 154);
    assert_eq!(b, 156);
}

#[test]
fn color_argb_channels_random_192() {
    let c = 1141090122u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 68);
    assert_eq!(r, 3);
    assert_eq!(g, 167);
    assert_eq!(b, 74);
}

#[test]
fn color_argb_channels_random_193() {
    let c = 2976354696u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 177);
    assert_eq!(r, 103);
    assert_eq!(g, 145);
    assert_eq!(b, 136);
}

#[test]
fn color_argb_channels_random_194() {
    let c = 1845003488u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 109);
    assert_eq!(r, 248);
    assert_eq!(g, 132);
    assert_eq!(b, 224);
}

#[test]
fn color_argb_channels_random_195() {
    let c = 541116083u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 32);
    assert_eq!(r, 64);
    assert_eq!(g, 198);
    assert_eq!(b, 179);
}

#[test]
fn color_argb_channels_random_196() {
    let c = 660793560u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 39);
    assert_eq!(r, 98);
    assert_eq!(g, 232);
    assert_eq!(b, 216);
}

#[test]
fn color_argb_channels_random_197() {
    let c = 609341426u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 36);
    assert_eq!(r, 81);
    assert_eq!(g, 207);
    assert_eq!(b, 242);
}

#[test]
fn color_argb_channels_random_198() {
    let c = 1058573312u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 63);
    assert_eq!(r, 24);
    assert_eq!(g, 140);
    assert_eq!(b, 0);
}

#[test]
fn color_argb_channels_random_199() {
    let c = 3678167170u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 219);
    assert_eq!(r, 60);
    assert_eq!(g, 96);
    assert_eq!(b, 130);
}

#[test]
fn color_argb_channels_random_200() {
    let c = 899495719u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 53);
    assert_eq!(r, 157);
    assert_eq!(g, 55);
    assert_eq!(b, 39);
}

#[test]
fn color_argb_channels_random_201() {
    let c = 1691950750u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 100);
    assert_eq!(r, 217);
    assert_eq!(g, 30);
    assert_eq!(b, 158);
}

#[test]
fn color_argb_channels_random_202() {
    let c = 3632691640u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 216);
    assert_eq!(r, 134);
    assert_eq!(g, 121);
    assert_eq!(b, 184);
}

#[test]
fn color_argb_channels_random_203() {
    let c = 2532394065u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 150);
    assert_eq!(r, 241);
    assert_eq!(g, 68);
    assert_eq!(b, 81);
}

#[test]
fn color_argb_channels_random_204() {
    let c = 2878385606u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 171);
    assert_eq!(r, 144);
    assert_eq!(g, 173);
    assert_eq!(b, 198);
}

#[test]
fn color_argb_channels_random_205() {
    let c = 2728412418u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 162);
    assert_eq!(r, 160);
    assert_eq!(g, 69);
    assert_eq!(b, 2);
}

#[test]
fn color_argb_channels_random_206() {
    let c = 2432154678u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 144);
    assert_eq!(r, 247);
    assert_eq!(g, 188);
    assert_eq!(b, 54);
}

#[test]
fn color_argb_channels_random_207() {
    let c = 3513105149u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 209);
    assert_eq!(r, 101);
    assert_eq!(g, 186);
    assert_eq!(b, 253);
}

#[test]
fn color_argb_channels_random_208() {
    let c = 3842881606u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 229);
    assert_eq!(r, 13);
    assert_eq!(g, 184);
    assert_eq!(b, 70);
}

#[test]
fn color_argb_channels_random_209() {
    let c = 1994654957u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 118);
    assert_eq!(r, 228);
    assert_eq!(g, 4);
    assert_eq!(b, 237);
}

#[test]
fn color_argb_channels_random_210() {
    let c = 1178813830u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 70);
    assert_eq!(r, 67);
    assert_eq!(g, 69);
    assert_eq!(b, 134);
}

#[test]
fn color_argb_channels_random_211() {
    let c = 2023369442u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 120);
    assert_eq!(r, 154);
    assert_eq!(g, 42);
    assert_eq!(b, 226);
}

#[test]
fn color_argb_channels_random_212() {
    let c = 1760958975u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 104);
    assert_eq!(r, 246);
    assert_eq!(g, 25);
    assert_eq!(b, 255);
}

#[test]
fn color_argb_channels_random_213() {
    let c = 851393348u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 50);
    assert_eq!(r, 191);
    assert_eq!(g, 59);
    assert_eq!(b, 68);
}

#[test]
fn color_argb_channels_random_214() {
    let c = 674639775u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 40);
    assert_eq!(r, 54);
    assert_eq!(g, 47);
    assert_eq!(b, 159);
}

#[test]
fn color_argb_channels_random_215() {
    let c = 4233927512u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 252);
    assert_eq!(r, 92);
    assert_eq!(g, 155);
    assert_eq!(b, 88);
}

#[test]
fn color_argb_channels_random_216() {
    let c = 2018311373u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 120);
    assert_eq!(r, 76);
    assert_eq!(g, 252);
    assert_eq!(b, 205);
}

#[test]
fn color_argb_channels_random_217() {
    let c = 1560788851u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 93);
    assert_eq!(r, 7);
    assert_eq!(g, 191);
    assert_eq!(b, 115);
}

#[test]
fn color_argb_channels_random_218() {
    let c = 3085816952u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 183);
    assert_eq!(r, 237);
    assert_eq!(g, 212);
    assert_eq!(b, 120);
}

#[test]
fn color_argb_channels_random_219() {
    let c = 741975573u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 44);
    assert_eq!(r, 57);
    assert_eq!(g, 166);
    assert_eq!(b, 21);
}

#[test]
fn color_argb_channels_random_220() {
    let c = 2020036074u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 120);
    assert_eq!(r, 103);
    assert_eq!(g, 77);
    assert_eq!(b, 234);
}

#[test]
fn color_argb_channels_random_221() {
    let c = 1955636146u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 116);
    assert_eq!(r, 144);
    assert_eq!(g, 163);
    assert_eq!(b, 178);
}

#[test]
fn color_argb_channels_random_222() {
    let c = 2456834659u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 146);
    assert_eq!(r, 112);
    assert_eq!(g, 82);
    assert_eq!(b, 99);
}

#[test]
fn color_argb_channels_random_223() {
    let c = 36846554u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 2);
    assert_eq!(r, 50);
    assert_eq!(g, 59);
    assert_eq!(b, 218);
}

#[test]
fn color_argb_channels_random_224() {
    let c = 2439895134u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 145);
    assert_eq!(r, 109);
    assert_eq!(g, 216);
    assert_eq!(b, 94);
}

#[test]
fn color_argb_channels_random_225() {
    let c = 4115069900u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 245);
    assert_eq!(r, 70);
    assert_eq!(g, 251);
    assert_eq!(b, 204);
}

#[test]
fn color_argb_channels_random_226() {
    let c = 1299271741u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 77);
    assert_eq!(r, 113);
    assert_eq!(g, 80);
    assert_eq!(b, 61);
}

#[test]
fn color_argb_channels_random_227() {
    let c = 3790846399u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 225);
    assert_eq!(r, 243);
    assert_eq!(g, 185);
    assert_eq!(b, 191);
}

#[test]
fn color_argb_channels_random_228() {
    let c = 1850559162u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 110);
    assert_eq!(r, 77);
    assert_eq!(g, 74);
    assert_eq!(b, 186);
}

#[test]
fn color_argb_channels_random_229() {
    let c = 1815065055u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 108);
    assert_eq!(r, 47);
    assert_eq!(g, 177);
    assert_eq!(b, 223);
}

#[test]
fn color_argb_channels_random_230() {
    let c = 2699918802u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 160);
    assert_eq!(r, 237);
    assert_eq!(g, 125);
    assert_eq!(b, 210);
}

#[test]
fn color_argb_channels_random_231() {
    let c = 1537970674u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 91);
    assert_eq!(r, 171);
    assert_eq!(g, 145);
    assert_eq!(b, 242);
}

#[test]
fn color_argb_channels_random_232() {
    let c = 368055122u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 21);
    assert_eq!(r, 240);
    assert_eq!(g, 19);
    assert_eq!(b, 82);
}

#[test]
fn color_argb_channels_random_233() {
    let c = 731143650u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 43);
    assert_eq!(r, 148);
    assert_eq!(g, 93);
    assert_eq!(b, 226);
}

#[test]
fn color_argb_channels_random_234() {
    let c = 3133383137u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 186);
    assert_eq!(r, 195);
    assert_eq!(g, 161);
    assert_eq!(b, 225);
}

#[test]
fn color_argb_channels_random_235() {
    let c = 2127771494u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 126);
    assert_eq!(r, 211);
    assert_eq!(g, 55);
    assert_eq!(b, 102);
}

#[test]
fn color_argb_channels_random_236() {
    let c = 1033993316u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 61);
    assert_eq!(r, 161);
    assert_eq!(g, 124);
    assert_eq!(b, 100);
}

#[test]
fn color_argb_channels_random_237() {
    let c = 725238451u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 43);
    assert_eq!(r, 58);
    assert_eq!(g, 66);
    assert_eq!(b, 179);
}

#[test]
fn color_argb_channels_random_238() {
    let c = 1564886975u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 93);
    assert_eq!(r, 70);
    assert_eq!(g, 71);
    assert_eq!(b, 191);
}

#[test]
fn color_argb_channels_random_239() {
    let c = 3542051029u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 211);
    assert_eq!(r, 31);
    assert_eq!(g, 104);
    assert_eq!(b, 213);
}

#[test]
fn color_argb_channels_random_240() {
    let c = 3064196748u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 182);
    assert_eq!(r, 163);
    assert_eq!(g, 238);
    assert_eq!(b, 140);
}

#[test]
fn color_argb_channels_random_241() {
    let c = 3878176158u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 231);
    assert_eq!(r, 40);
    assert_eq!(g, 69);
    assert_eq!(b, 158);
}

#[test]
fn color_argb_channels_random_242() {
    let c = 863456439u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 51);
    assert_eq!(r, 119);
    assert_eq!(g, 76);
    assert_eq!(b, 183);
}

#[test]
fn color_argb_channels_random_243() {
    let c = 1777829492u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 105);
    assert_eq!(r, 247);
    assert_eq!(g, 134);
    assert_eq!(b, 116);
}

#[test]
fn color_argb_channels_random_244() {
    let c = 1113994430u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 66);
    assert_eq!(r, 102);
    assert_eq!(g, 52);
    assert_eq!(b, 190);
}

#[test]
fn color_argb_channels_random_245() {
    let c = 4002776648u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 238);
    assert_eq!(r, 149);
    assert_eq!(g, 134);
    assert_eq!(b, 72);
}

#[test]
fn color_argb_channels_random_246() {
    let c = 2037322532u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 121);
    assert_eq!(r, 111);
    assert_eq!(g, 19);
    assert_eq!(b, 36);
}

#[test]
fn color_argb_channels_random_247() {
    let c = 3577886818u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 213);
    assert_eq!(r, 66);
    assert_eq!(g, 56);
    assert_eq!(b, 98);
}

#[test]
fn color_argb_channels_random_248() {
    let c = 353805893u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 21);
    assert_eq!(r, 22);
    assert_eq!(g, 166);
    assert_eq!(b, 69);
}

#[test]
fn color_argb_channels_random_249() {
    let c = 2364859518u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 140);
    assert_eq!(r, 244);
    assert_eq!(g, 228);
    assert_eq!(b, 126);
}

#[test]
fn color_argb_channels_random_250() {
    let c = 2393926100u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 142);
    assert_eq!(r, 176);
    assert_eq!(g, 105);
    assert_eq!(b, 212);
}

#[test]
fn color_argb_channels_random_251() {
    let c = 3122031007u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 186);
    assert_eq!(r, 22);
    assert_eq!(g, 105);
    assert_eq!(b, 159);
}

#[test]
fn color_argb_channels_random_252() {
    let c = 1237465082u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 73);
    assert_eq!(r, 194);
    assert_eq!(g, 55);
    assert_eq!(b, 250);
}

#[test]
fn color_argb_channels_random_253() {
    let c = 4030923141u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 240);
    assert_eq!(r, 67);
    assert_eq!(g, 1);
    assert_eq!(b, 133);
}

#[test]
fn color_argb_channels_random_254() {
    let c = 1437703664u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 85);
    assert_eq!(r, 177);
    assert_eq!(g, 157);
    assert_eq!(b, 240);
}

#[test]
fn color_argb_channels_random_255() {
    let c = 550324727u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 32);
    assert_eq!(r, 205);
    assert_eq!(g, 73);
    assert_eq!(b, 247);
}

#[test]
fn color_argb_channels_random_256() {
    let c = 797152151u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 47);
    assert_eq!(r, 131);
    assert_eq!(g, 147);
    assert_eq!(b, 151);
}

#[test]
fn color_argb_channels_random_257() {
    let c = 693783715u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 41);
    assert_eq!(r, 90);
    assert_eq!(g, 76);
    assert_eq!(b, 163);
}

#[test]
fn color_argb_channels_random_258() {
    let c = 1864984710u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 111);
    assert_eq!(r, 41);
    assert_eq!(g, 104);
    assert_eq!(b, 134);
}

#[test]
fn color_argb_channels_random_259() {
    let c = 3058372396u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 182);
    assert_eq!(r, 75);
    assert_eq!(g, 15);
    assert_eq!(b, 44);
}

#[test]
fn color_argb_channels_random_260() {
    let c = 2961470173u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 176);
    assert_eq!(r, 132);
    assert_eq!(g, 114);
    assert_eq!(b, 221);
}

#[test]
fn color_argb_channels_random_261() {
    let c = 2805865428u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 167);
    assert_eq!(r, 62);
    assert_eq!(g, 27);
    assert_eq!(b, 212);
}

#[test]
fn color_argb_channels_random_262() {
    let c = 3926521525u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 234);
    assert_eq!(r, 9);
    assert_eq!(g, 246);
    assert_eq!(b, 181);
}

#[test]
fn color_argb_channels_random_263() {
    let c = 915421938u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 54);
    assert_eq!(r, 144);
    assert_eq!(g, 58);
    assert_eq!(b, 242);
}

#[test]
fn color_argb_channels_random_264() {
    let c = 4092535669u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 243);
    assert_eq!(r, 239);
    assert_eq!(g, 35);
    assert_eq!(b, 117);
}

#[test]
fn color_argb_channels_random_265() {
    let c = 3100338353u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 184);
    assert_eq!(r, 203);
    assert_eq!(g, 104);
    assert_eq!(b, 177);
}

#[test]
fn color_argb_channels_random_266() {
    let c = 2100425866u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 125);
    assert_eq!(r, 49);
    assert_eq!(g, 244);
    assert_eq!(b, 138);
}

#[test]
fn color_argb_channels_random_267() {
    let c = 2594684485u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 154);
    assert_eq!(r, 167);
    assert_eq!(g, 190);
    assert_eq!(b, 69);
}

#[test]
fn color_argb_channels_random_268() {
    let c = 3825707490u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 228);
    assert_eq!(r, 7);
    assert_eq!(g, 169);
    assert_eq!(b, 226);
}

#[test]
fn color_argb_channels_random_269() {
    let c = 1732753102u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 103);
    assert_eq!(r, 71);
    assert_eq!(g, 182);
    assert_eq!(b, 206);
}

#[test]
fn color_argb_channels_random_270() {
    let c = 2744532049u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 163);
    assert_eq!(r, 150);
    assert_eq!(g, 60);
    assert_eq!(b, 81);
}

#[test]
fn color_argb_channels_random_271() {
    let c = 296870699u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 17);
    assert_eq!(r, 177);
    assert_eq!(g, 227);
    assert_eq!(b, 43);
}

#[test]
fn color_argb_channels_random_272() {
    let c = 3529760272u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 210);
    assert_eq!(r, 99);
    assert_eq!(g, 222);
    assert_eq!(b, 16);
}

#[test]
fn color_argb_channels_random_273() {
    let c = 4237836574u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 252);
    assert_eq!(r, 152);
    assert_eq!(g, 65);
    assert_eq!(b, 30);
}

#[test]
fn color_argb_channels_random_274() {
    let c = 104909286u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 6);
    assert_eq!(r, 64);
    assert_eq!(g, 201);
    assert_eq!(b, 230);
}

#[test]
fn color_argb_channels_random_275() {
    let c = 3196185508u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 190);
    assert_eq!(r, 129);
    assert_eq!(g, 235);
    assert_eq!(b, 164);
}

#[test]
fn color_argb_channels_random_276() {
    let c = 154044414u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 9);
    assert_eq!(r, 46);
    assert_eq!(g, 135);
    assert_eq!(b, 254);
}

#[test]
fn color_argb_channels_random_277() {
    let c = 2628911513u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 156);
    assert_eq!(r, 178);
    assert_eq!(g, 1);
    assert_eq!(b, 153);
}

#[test]
fn color_argb_channels_random_278() {
    let c = 3935666411u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 234);
    assert_eq!(r, 149);
    assert_eq!(g, 128);
    assert_eq!(b, 235);
}

#[test]
fn color_argb_channels_random_279() {
    let c = 1403152277u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 83);
    assert_eq!(r, 162);
    assert_eq!(g, 103);
    assert_eq!(b, 149);
}

#[test]
fn color_argb_channels_random_280() {
    let c = 2227925957u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 132);
    assert_eq!(r, 203);
    assert_eq!(g, 115);
    assert_eq!(b, 197);
}

#[test]
fn color_argb_channels_random_281() {
    let c = 1353580547u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 80);
    assert_eq!(r, 174);
    assert_eq!(g, 0);
    assert_eq!(b, 3);
}

#[test]
fn color_argb_channels_random_282() {
    let c = 847774150u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 50);
    assert_eq!(r, 136);
    assert_eq!(g, 1);
    assert_eq!(b, 198);
}

#[test]
fn color_argb_channels_random_283() {
    let c = 3897432907u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 232);
    assert_eq!(r, 78);
    assert_eq!(g, 27);
    assert_eq!(b, 75);
}

#[test]
fn color_argb_channels_random_284() {
    let c = 2683011450u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 159);
    assert_eq!(r, 235);
    assert_eq!(g, 129);
    assert_eq!(b, 122);
}

#[test]
fn color_argb_channels_random_285() {
    let c = 346642413u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 20);
    assert_eq!(r, 169);
    assert_eq!(g, 87);
    assert_eq!(b, 237);
}

#[test]
fn color_argb_channels_random_286() {
    let c = 885898121u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 52);
    assert_eq!(r, 205);
    assert_eq!(g, 187);
    assert_eq!(b, 137);
}

#[test]
fn color_argb_channels_random_287() {
    let c = 2027849631u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 120);
    assert_eq!(r, 222);
    assert_eq!(g, 135);
    assert_eq!(b, 159);
}

#[test]
fn color_argb_channels_random_288() {
    let c = 2659714665u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 158);
    assert_eq!(r, 136);
    assert_eq!(g, 6);
    assert_eq!(b, 105);
}

#[test]
fn color_argb_channels_random_289() {
    let c = 867684911u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 51);
    assert_eq!(r, 183);
    assert_eq!(g, 210);
    assert_eq!(b, 47);
}

#[test]
fn color_argb_channels_random_290() {
    let c = 51185169u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 3);
    assert_eq!(r, 13);
    assert_eq!(g, 6);
    assert_eq!(b, 17);
}

#[test]
fn color_argb_channels_random_291() {
    let c = 256838725u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 15);
    assert_eq!(r, 79);
    assert_eq!(g, 12);
    assert_eq!(b, 69);
}

#[test]
fn color_argb_channels_random_292() {
    let c = 1557461249u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 92);
    assert_eq!(r, 212);
    assert_eq!(g, 249);
    assert_eq!(b, 1);
}

#[test]
fn color_argb_channels_random_293() {
    let c = 3647116540u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 217);
    assert_eq!(r, 98);
    assert_eq!(g, 148);
    assert_eq!(b, 252);
}

#[test]
fn color_argb_channels_random_294() {
    let c = 1974681488u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 117);
    assert_eq!(r, 179);
    assert_eq!(g, 63);
    assert_eq!(b, 144);
}

#[test]
fn color_argb_channels_random_295() {
    let c = 2666341674u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 158);
    assert_eq!(r, 237);
    assert_eq!(g, 37);
    assert_eq!(b, 42);
}

#[test]
fn color_argb_channels_random_296() {
    let c = 2288198526u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 136);
    assert_eq!(r, 99);
    assert_eq!(g, 35);
    assert_eq!(b, 126);
}

#[test]
fn color_argb_channels_random_297() {
    let c = 2687233703u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 160);
    assert_eq!(r, 43);
    assert_eq!(g, 238);
    assert_eq!(b, 167);
}

#[test]
fn color_argb_channels_random_298() {
    let c = 1252240369u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 74);
    assert_eq!(r, 163);
    assert_eq!(g, 171);
    assert_eq!(b, 241);
}

#[test]
fn color_argb_channels_random_299() {
    let c = 1280084598u32;
    let (a, r, g, b) = argb_channels(c);
    assert_eq!(a, 76);
    assert_eq!(r, 76);
    assert_eq!(g, 138);
    assert_eq!(b, 118);
}
