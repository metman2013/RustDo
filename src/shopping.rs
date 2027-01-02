//! Shopping lists: items with a quantity, grouped by aisle, ticked into the basket, and
//! remembered so they can be bought again.
//!
//! An item is an ordinary task (so it syncs, shares and backs up like one) with a quantity
//! beside its title. Which aisle it's in isn't stored with it: RustDo guesses from common
//! words in the app's languages, and an item someone moved is remembered for the list. What
//! was bought before lives with the list too, so everyone in it gets the same suggestions.

use crate::i18n::{self, tr};
use crate::model::{sort_tasks, Store, Task, TaskList, View};
use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;
use uuid::Uuid;

/// How many items a list remembers. It travels as one item, which sharing takes up to 64 KB
/// of, encrypted.
const MAX_BOUGHT: usize = 200;
const MAX_MOVED: usize = 200;
/// Longer names aren't remembered (someone pasted a whole text).
const MAX_NAME: usize = 60;

/// Where in the shop, roughly in the order of a walk through it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Aisle {
    Produce,
    Bakery,
    Dairy,
    Meat,
    Frozen,
    Pantry,
    Snacks,
    Drinks,
    Care,
    Household,
    Baby,
    Pets,
    Other,
}

impl Aisle {
    pub const ALL: [Aisle; 13] = [
        Self::Produce,
        Self::Bakery,
        Self::Dairy,
        Self::Meat,
        Self::Frozen,
        Self::Pantry,
        Self::Snacks,
        Self::Drinks,
        Self::Care,
        Self::Household,
        Self::Baby,
        Self::Pets,
        Self::Other,
    ];

    /// As stored (never translated).
    pub fn id(self) -> &'static str {
        match self {
            Self::Produce => "produce",
            Self::Bakery => "bakery",
            Self::Dairy => "dairy",
            Self::Meat => "meat",
            Self::Frozen => "frozen",
            Self::Pantry => "pantry",
            Self::Snacks => "snacks",
            Self::Drinks => "drinks",
            Self::Care => "care",
            Self::Household => "household",
            Self::Baby => "baby",
            Self::Pets => "pets",
            Self::Other => "other",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.id() == id)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Produce => tr("Fruit and vegetables"),
            Self::Bakery => tr("Bread and bakery"),
            Self::Dairy => tr("Dairy and eggs"),
            Self::Meat => tr("Meat and fish"),
            Self::Frozen => tr("Frozen"),
            Self::Pantry => tr("Cupboard"),
            Self::Snacks => tr("Sweets and snacks"),
            Self::Drinks => tr("Drinks"),
            Self::Care => tr("Health and beauty"),
            Self::Household => tr("Household"),
            Self::Baby => tr("Baby"),
            Self::Pets => tr("Pets"),
            Self::Other => tr("Everything else"),
        }
    }
}

/// Something bought before.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bought {
    #[serde(rename = "n")]
    pub name: String,
    /// How many times.
    #[serde(rename = "c", default)]
    pub times: u32,
    /// The last time.
    #[serde(rename = "d")]
    pub last: NaiveDate,
}

/// Lower case without accents, so "Käse", "kase" and "KÄSE" are one thing.
pub fn key(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.trim().chars().flat_map(char::to_lowercase) {
        match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => out.push('a'),
            'è' | 'é' | 'ê' | 'ë' => out.push('e'),
            'ì' | 'í' | 'î' | 'ï' => out.push('i'),
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' => out.push('o'),
            'ù' | 'ú' | 'û' | 'ü' => out.push('u'),
            'ç' => out.push('c'),
            'ñ' => out.push('n'),
            'ß' => out.push_str("ss"),
            'œ' => out.push_str("oe"),
            '’' => out.push('\''),
            c if c.is_whitespace() => {
                if !out.ends_with(' ') {
                    out.push(' ');
                }
            }
            c => out.push(c),
        }
    }
    out
}

// ---------------------------------------------------------------------- quantities

const UNITS: &[&str] = &[
    "g", "gr", "kg", "mg", "l", "ml", "cl", "dl", "lt", "oz", "lb", "lbs", "pt", "qt", "gal", "gallon", "gallons", "litre", "litres", "liter", "liters",
    "litro", "litros", "pint", "pints", "pound", "pounds", "pfund", "pack", "packs", "pk", "packet", "packets", "pkg", "can", "cans", "tin", "tins",
    "jar", "jars", "bottle", "bottles", "box", "boxes", "bag", "bags", "bunch", "bunches", "loaf", "loaves", "dozen", "cup", "cups", "slice", "slices",
    "roll", "rolls", "stuck", "stk", "st", "packung", "packungen", "pck", "packchen", "dose", "dosen", "glas", "glaser", "flasche", "flaschen", "kiste",
    "kisten", "beutel", "bund", "tute", "tuten", "becher", "scheiben", "rolle", "rollen", "dutzend", "paquete", "paquetes", "lata", "latas", "bote",
    "botes", "botella", "botellas", "caja", "cajas", "bolsa", "bolsas", "manojo", "manojos", "docena", "docenas", "kilo", "kilos", "barra", "barras",
    "rebanadas", "rollos", "paquet", "paquets", "boite", "boites", "bocal", "bocaux", "bouteille", "bouteilles", "sachet", "sachets", "botte", "bottes",
    "douzaine", "douzaines", "tranche", "tranches", "rouleau", "rouleaux", "livre", "livres", "brique", "briques",
];

fn is_unit(word: &str) -> bool {
    UNITS.contains(&key(word).trim_end_matches('.'))
}

/// "2", "1.5", "1,5", "1/2", "½", "2-3".
fn is_number(s: &str) -> bool {
    !s.is_empty()
        && s.chars().count() <= 6
        && s.chars().any(|c| c.is_ascii_digit() || "½¼¾⅓⅔".contains(c))
        && s.chars().all(|c| c.is_ascii_digit() || ".,/-½¼¾⅓⅔".contains(c))
        && !s.starts_with(['.', ',', '/', '-'])
        && !s.ends_with(['.', ',', '/', '-'])
}

/// "2x", "x2", "2×": the number.
fn times(s: &str) -> Option<&str> {
    let s = s.strip_suffix(['x', 'X', '×']).or_else(|| s.strip_prefix(['x', 'X', '×']))?;
    is_number(s).then_some(s)
}

/// "500g", "1.5l": the number and the unit.
fn joined(s: &str) -> Option<(&str, &str)> {
    let at = s.find(|c: char| c.is_alphabetic())?;
    let (n, unit) = s.split_at(at);
    (is_number(n) && is_unit(unit)).then_some((n, unit))
}

/// One amount at the start of `words`: how many words it takes and how to write it.
fn amount(words: &[&str]) -> Option<(usize, String)> {
    let first = *words.first()?;
    if let Some(n) = times(first) {
        return Some((1, n.to_string()));
    }
    if let Some((n, unit)) = joined(first) {
        return Some((1, format!("{n} {unit}")));
    }
    if !is_number(first) {
        return None;
    }
    match words.get(1) {
        Some(x) if ["x", "X", "×"].contains(x) => Some((2, first.to_string())),
        Some(u) if is_unit(u) => Some((2, format!("{first} {u}"))),
        _ => Some((1, first.to_string())),
    }
}

/// What was typed, as the item and its quantity: "Milk 2", "2x milk", "500 g flour",
/// "2 packs of crisps". No quantity in it: the text as it is.
pub fn split_quantity(text: &str) -> (String, Option<String>) {
    let text = text.trim();
    let words: Vec<&str> = text.split_whitespace().collect();
    if let Some((n, quantity)) = amount(&words) {
        let mut rest = &words[n..];
        // "2 packs of crisps", "500 g de farine", "1 l d'eau".
        let unit = quantity.contains(' ');
        if unit && rest.len() > 1 && ["of", "de", "von"].contains(&rest[0].to_lowercase().as_str()) {
            rest = &rest[1..];
        }
        let mut name = rest.join(" ");
        if unit {
            for d in ["d'", "d’", "D'", "D’"] {
                if let Some(r) = name.strip_prefix(d).filter(|r| !r.is_empty()) {
                    name = r.to_string();
                    break;
                }
            }
        }
        // Something has to be left that reads like an item ("7 Up" stays as typed).
        if name.chars().filter(|c| c.is_alphabetic()).count() >= 2 && !(key(&name) == "up" && quantity == "7") {
            let mut chars = name.chars();
            let first: String = chars.next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
            return (first + chars.as_str(), Some(quantity));
        }
        return (text.to_string(), None);
    }
    // At the end: the longest that is all amount.
    for take in [2, 1] {
        if words.len() > take {
            let tail = &words[words.len() - take..];
            // "Milk x 2"
            if take == 2 && ["x", "X", "×"].contains(&tail[0]) && is_number(tail[1]) {
                return (words[..words.len() - 2].join(" "), Some(tail[1].to_string()));
            }
            if let Some((n, quantity)) = amount(tail) {
                if n == take {
                    return (words[..words.len() - take].join(" "), Some(quantity));
                }
            }
        }
    }
    (text.to_string(), None)
}

/// The same for something still being typed: "2 b" is two of something with a b.
pub fn split_typed(text: &str) -> (String, Option<String>) {
    let words: Vec<&str> = text.split_whitespace().collect();
    match amount(&words) {
        Some((n, quantity)) if n < words.len() => (words[n..].join(" "), Some(quantity)),
        _ => split_quantity(text),
    }
}

// ---------------------------------------------------------------------- aisles

/// Common items by aisle, for each language. Several words are a phrase. Words starting with
/// "!" decide wherever they are ("frozen peas" are frozen, not vegetables).
type Words = [(Aisle, &'static str); 12];

const EN: Words = [
    (Aisle::Produce, "fruit, vegetable, veg, apple, banana, orange, lemon, lime, grape, strawberry, blueberry, raspberry, blackberry, berry, cherry, peach, pear, plum, mango, pineapple, melon, watermelon, kiwi, avocado, grapefruit, mandarin, clementine, tangerine, pomegranate, fig, nectarine, apricot, tomato, potato, sweet potato, onion, spring onion, green onion, scallion, garlic, carrot, cucumber, pepper, bell pepper, broccoli, cauliflower, lettuce, salad, spinach, kale, cabbage, mushroom, zucchini, courgette, eggplant, aubergine, celery, leek, corn on the cob, radish, beetroot, beet, asparagus, green bean, pea, pumpkin, squash, ginger, chili, chilli, jalapeno, herb, basil, parsley, cilantro, coriander, mint, dill, thyme, rosemary, chive, arugula, rocket, sprout, turnip, parsnip, artichoke, flower, tofu, hummus"),
    (Aisle::Bakery, "bread, loaf, bun, roll, bagel, baguette, toast, tortilla, wrap, pita, naan, croissant, muffin, cake, pie, donut, doughnut, pastry, brioche, burger bun, hot dog bun, english muffin, crumpet, scone, sourdough, garlic bread, birthday cake, cupcake"),
    (Aisle::Dairy, "milk, cheese, butter, yogurt, yoghurt, egg, cream, sour cream, whipped cream, cream cheese, cottage cheese, cheddar, mozzarella, parmesan, feta, ricotta, halloumi, brie, half and half, creamer, margarine, buttermilk, kefir, oat milk, almond milk, soy milk, custard, cheese slice, string cheese"),
    (Aisle::Meat, "meat, chicken, beef, pork, ham, bacon, sausage, turkey, lamb, steak, mince, minced meat, ground beef, ground turkey, meatball, salami, pepperoni, hot dog, burger, fish, salmon, tuna steak, cod, shrimp, prawn, crab, seafood, chicken breast, chicken wing, rib, deli meat, lunch meat, roast, chop, drumstick, tilapia, lobster, mussel"),
    (Aisle::Frozen, "!frozen, ice cream, ice, ice cube, popsicle, ice lolly, pizza, fries, french fries, tater tot, fish finger, fish stick, chicken nugget, nugget, waffle, sorbet, oven chip, hash brown"),
    (Aisle::Pantry, "!canned, !tinned, !dried, pasta, spaghetti, macaroni, noodle, rice, flour, sugar, brown sugar, salt, black pepper, oil, olive oil, vegetable oil, vinegar, cereal, oat, oatmeal, porridge, granola, muesli, soup, broth, stock, stock cube, bean, baked bean, lentil, chickpea, tomato sauce, tomato paste, pasta sauce, sauce, soy sauce, hot sauce, ketchup, mustard, mayonnaise, mayo, honey, jam, jelly, peanut butter, nutella, syrup, maple syrup, spice, seasoning, cinnamon, paprika, cumin, oregano, vanilla, garlic powder, onion powder, chili powder, baking powder, baking soda, yeast, cocoa, cornstarch, cornflour, tuna, sardine, olive, pickle, salsa, corn, sweetcorn, coconut milk, salad dressing, dressing, gravy, breadcrumb, pancake mix, cake mix, mac and cheese, taco shell, couscous, quinoa, curry paste, bbq sauce, barbecue sauce, raisin, relish, pesto, ramen"),
    (Aisle::Snacks, "chocolate, candy, sweet, crisp, chip, potato chip, tortilla chip, cookie, biscuit, cracker, nut, peanut, almond, cashew, walnut, pistachio, popcorn, pretzel, gum, chewing gum, granola bar, cereal bar, protein bar, marshmallow, snack, trail mix, chocolate bar, beef jerky, rice cake, gummy bear, oreo"),
    (Aisle::Drinks, "water, sparkling water, juice, orange juice, apple juice, lemonade, soda, pop, cola, coke, coca cola, pepsi, sprite, beer, wine, red wine, white wine, coffee, tea, coffee bean, ground coffee, green tea, iced tea, hot chocolate, energy drink, sports drink, gatorade, squash drink, cordial, tonic, tonic water, gin, vodka, whisky, whiskey, rum, champagne, prosecco, cider, smoothie, coffee pod, k cup, drink, ginger ale"),
    (Aisle::Care, "shampoo, conditioner, soap, hand soap, body wash, shower gel, toothpaste, toothbrush, floss, mouthwash, deodorant, razor, shaving cream, lotion, sunscreen, sun cream, tampon, pad, makeup, lip balm, cotton bud, cotton pad, q tip, band aid, plaster, bandage, medicine, painkiller, ibuprofen, paracetamol, tylenol, aspirin, vitamin, cough syrup, cough drop, tissue, face wash, hair gel, hairspray, nail polish, condom, contact solution, prescription, moisturizer, moisturiser"),
    (Aisle::Household, "toilet paper, toilet roll, paper towel, kitchen roll, napkin, detergent, laundry detergent, washing powder, washing up liquid, dish soap, dishwasher tablet, dishwasher pod, fabric softener, bleach, cleaner, sponge, trash bag, garbage bag, bin bag, bin liner, foil, aluminum foil, tin foil, cling film, plastic wrap, parchment paper, baking paper, ziploc bag, freezer bag, sandwich bag, battery, light bulb, lightbulb, candle, match, lighter, broom, mop, glove, air freshener, disinfectant, paper plate, plastic cup, tape, charcoal, stain remover, dryer sheet, pen, envelope, stamp"),
    (Aisle::Baby, "!baby, diaper, nappy, baby food, baby wipe, wipe, formula, pacifier, dummy"),
    (Aisle::Pets, "dog food, cat food, cat litter, kitty litter, litter, dog treat, cat treat, pet food, bird seed, fish food, poop bag, hay"),
];

const DE: Words = [
    (Aisle::Produce, "obst, gemuse, apfel, banane, orange, apfelsine, zitrone, limette, traube, weintraube, erdbeere, heidelbeere, blaubeere, himbeere, brombeere, beere, johannisbeere, kirsche, pfirsich, birne, pflaume, zwetschge, mango, ananas, melone, kiwi, avocado, grapefruit, mandarine, clementine, granatapfel, feige, nektarine, aprikose, tomate, kartoffel, susskartoffel, zwiebel, fruhlingszwiebel, lauchzwiebel, knoblauch, karotte, mohre, gurke, paprika, brokkoli, broccoli, blumenkohl, salat, kopfsalat, eisbergsalat, feldsalat, rucola, spinat, grunkohl, kohl, weisskohl, rotkohl, rosenkohl, pilz, champignon, zucchini, aubergine, sellerie, lauch, porree, radieschen, rettich, rote bete, spargel, bohne, erbse, kurbis, ingwer, chili, krauter, basilikum, petersilie, koriander, minze, dill, thymian, rosmarin, schnittlauch, kohlrabi, fenchel, blume, tofu, suppengrun, pastinake, kopfsalat"),
    (Aisle::Bakery, "brot, brotchen, semmel, weckle, toast, toastbrot, baguette, brezel, laugenstange, croissant, hornchen, kuchen, torte, wrap, tortilla, fladenbrot, knackebrot, berliner, krapfen, geback, burgerbrotchen, schrippe, aufbackbrotchen, muffin, zopf"),
    (Aisle::Dairy, "milch, kase, butter, joghurt, jogurt, ei, eier, sahne, schmand, creme fraiche, saure sahne, schlagsahne, quark, frischkase, gouda, emmentaler, mozzarella, parmesan, feta, hirtenkase, huttenkase, margarine, buttermilch, kefir, skyr, hafermilch, mandelmilch, sojamilch, pudding, mascarpone, ricotta, camembert, hafersahne, reibekase"),
    (Aisle::Meat, "fleisch, hahnchen, huhn, hahnchenbrust, pute, rind, rindfleisch, schwein, hackfleisch, hack, gehacktes, schinken, speck, wurst, wurstchen, bratwurst, salami, aufschnitt, steak, schnitzel, gulasch, lamm, fisch, lachs, kabeljau, forelle, garnele, krabbe, leberwurst, leberkase, mettwurst, kassler, kotelett, filet, braten, frikadelle, rouladen"),
    (Aisle::Frozen, "!tiefkuhl, !tk, !gefroren, !gefrorene, eis, eiscreme, eiswurfel, pizza, pommes, fischstabchen, kroketten, rosti, speiseeis, nuggets"),
    (Aisle::Pantry, "!dosen, nudel, pasta, spaghetti, reis, mehl, zucker, puderzucker, vanillezucker, salz, pfeffer, ol, olivenol, sonnenblumenol, rapsol, essig, musli, haferflocken, cornflakes, suppe, bruhe, linsen, kichererbsen, kidneybohnen, tomatensauce, tomatensosse, tomatenmark, passierte tomaten, sosse, sauce, sojasosse, sojasauce, ketchup, senf, mayonnaise, mayo, honig, marmelade, konfiture, erdnussbutter, nutella, sirup, gewurz, zimt, paprikapulver, currypulver, curry, oregano, vanille, backpulver, natron, hefe, kakao, speisestarke, thunfisch, sardinen, oliven, essiggurken, gewurzgurken, mais, kokosmilch, salatdressing, semmelbrosel, paniermehl, couscous, quinoa, bulgur, rosinen, pesto, puddingpulver, knodel, sauerkraut, apfelmus, lasagneplatten, griess, aufstrich, backpapierfrei"),
    (Aisle::Snacks, "schokolade, schoki, sussigkeiten, bonbon, gummibarchen, chips, keks, platzchen, cracker, nusse, nuss, erdnusse, mandel, cashew, walnuss, pistazie, popcorn, salzstangen, kaugummi, musliriegel, riegel, praline, waffel, snack, lakritz, flips, studentenfutter, zwieback"),
    (Aisle::Drinks, "wasser, mineralwasser, sprudel, saft, apfelsaft, orangensaft, schorle, apfelschorle, limonade, limo, cola, fanta, sprite, bier, wein, rotwein, weisswein, sekt, kaffee, kaffeebohnen, kaffeepads, kaffeekapseln, espresso, tee, eistee, energydrink, gin, wodka, whisky, rum, likor, getranke, getrank, smoothie, tonic, glühwein, radler, spezi"),
    (Aisle::Care, "shampoo, spulung, seife, handseife, duschgel, zahnpasta, zahncreme, zahnburste, zahnseide, mundwasser, mundspulung, deo, deodorant, rasierer, rasierschaum, rasierklingen, creme, handcreme, bodylotion, sonnencreme, sonnenmilch, tampons, binden, slipeinlagen, schminke, lippenpflege, lippenbalsam, wattestabchen, wattepads, pflaster, verband, medikamente, medikament, schmerztabletten, tabletten, ibuprofen, paracetamol, aspirin, vitamine, hustensaft, hustenbonbon, taschentucher, tempos, haargel, haarspray, nagellack, kondome, rezept, nasenspray"),
    (Aisle::Household, "toilettenpapier, klopapier, kuchenrolle, kuchenpapier, serviette, waschmittel, spulmittel, spulmaschinentabs, tabs, weichspuler, reiniger, putzmittel, bleiche, schwamm, mullbeutel, mullsack, mulltuten, alufolie, frischhaltefolie, backpapier, gefrierbeutel, batterie, gluhbirne, kerze, streichholzer, feuerzeug, besen, handschuhe, lufterfrischer, desinfektionsmittel, klebeband, grillkohle, klarspuler, entkalker, putzlappen, wischmopp, staubsaugerbeutel, briefmarken, stifte, pappteller, geschirrtuch"),
    (Aisle::Baby, "!baby, windel, feuchttucher, schnuller, folgemilch, babynahrung, babybrei, pre milch"),
    (Aisle::Pets, "hundefutter, katzenfutter, katzenstreu, streu, tierfutter, leckerli, vogelfutter, fischfutter, kotbeutel, heu, futter"),
];

const ES: Words = [
    (Aisle::Produce, "fruta, verdura, manzana, platano, banana, naranja, limon, lima, uva, fresa, frutilla, arandano, frambuesa, mora, cereza, melocoton, durazno, pera, ciruela, mango, pina, melon, sandia, kiwi, aguacate, palta, pomelo, mandarina, granada, higo, nectarina, albaricoque, tomate, patata, papa, boniato, batata, cebolla, cebolleta, ajo, zanahoria, pepino, pimiento, brocoli, coliflor, lechuga, ensalada, espinaca, repollo, col, seta, champinon, calabacin, berenjena, apio, puerro, rabano, remolacha, esparrago, judia verde, ejote, guisante, calabaza, jengibre, chile, guindilla, hierba, albahaca, perejil, cilantro, menta, hierbabuena, eneldo, tomillo, romero, rucula, alcachofa, flor, tofu, papaya, hummus"),
    (Aisle::Bakery, "pan, barra de pan, pan de molde, panecillo, bollo, baguette, tostada, tortilla de trigo, tortilla de maiz, croissant, cruasan, magdalena, bizcocho, pastel, tarta, rosquilla, donut, empanada, pan rallado fresco, churro, pan de hamburguesa, napolitana"),
    (Aisle::Dairy, "leche, queso, mantequilla, yogur, huevo, nata, crema, queso crema, queso fresco, requeson, mozzarella, parmesano, feta, ricotta, margarina, kefir, leche de avena, leche de almendras, leche de soja, natillas, flan, cuajada, queso rallado"),
    (Aisle::Meat, "carne, pollo, ternera, cerdo, jamon, beicon, tocino, bacon, salchicha, chorizo, salchichon, salami, pavo, cordero, filete, carne picada, carne molida, albondiga, hamburguesa, embutido, pescado, salmon, merluza, bacalao, gamba, camaron, langostino, marisco, calamar, mejillon, lomo, costilla, fiambre, pechuga, pechuga de pollo, pulpo"),
    (Aisle::Frozen, "!congelado, !congelada, !congelados, !congeladas, helado, hielo, pizza, patatas fritas congeladas, palitos de pescado, croqueta, nugget, polo, sorbete"),
    (Aisle::Pantry, "pasta, espagueti, macarron, fideo, arroz, harina, azucar, sal, pimienta, aceite, aceite de oliva, vinagre, cereal, avena, muesli, granola, sopa, caldo, alubia, judia, frijol, lenteja, garbanzo, salsa de tomate, tomate frito, tomate triturado, salsa, salsa de soja, ketchup, mostaza, mayonesa, miel, mermelada, mantequilla de cacahuete, crema de cacahuete, nutella, sirope, especia, canela, pimenton, comino, oregano, vainilla, levadura, bicarbonato, cacao, maicena, atun, lata de atun, sardina, aceituna, pepinillo, maiz, leche de coco, pan rallado, cuscus, quinoa, pasa, pesto, conserva, pure"),
    (Aisle::Snacks, "chocolate, caramelo, golosina, chuche, dulce, patatas fritas, papas fritas, galleta, galletita, nuez, nueces, frutos secos, cacahuete, almendra, anacardo, pistacho, pipa, palomita, chicle, barrita, barrita de cereales, snack, turron, bombon, gominola"),
    (Aisle::Drinks, "agua, agua con gas, zumo, jugo, limonada, refresco, gaseosa, cola, coca cola, pepsi, fanta, cerveza, vino, vino tinto, vino blanco, cava, cafe, te, infusion, manzanilla, capsula de cafe, bebida, ginebra, vodka, whisky, ron, champan, sidra, batido, tonica, horchata"),
    (Aisle::Care, "champu, acondicionador, suavizante de pelo, jabon, jabon de manos, gel, gel de ducha, pasta de dientes, dentifrico, cepillo de dientes, hilo dental, enjuague bucal, desodorante, cuchilla, maquinilla, espuma de afeitar, crema hidratante, crema de manos, crema solar, protector solar, tampon, compresa, maquillaje, bastoncillo, algodon, tirita, curita, venda, medicina, medicamento, ibuprofeno, paracetamol, aspirina, vitamina, jarabe, panuelo, gomina, laca, condon, preservativo, receta"),
    (Aisle::Household, "papel higienico, papel de cocina, rollo de cocina, servilleta, detergente, lavavajillas, pastillas para lavavajillas, suavizante, lejia, cloro, limpiador, esponja, estropajo, bolsa de basura, papel de aluminio, papel aluminio, film transparente, papel de horno, papel vegetal, bolsa para congelar, pila, bateria, bombilla, foco, vela, cerilla, fosforo, mechero, encendedor, escoba, fregona, guante, ambientador, desinfectante, cinta adhesiva, carbon, quitamanchas, boligrafo, sello, limpiacristales, insecticida"),
    (Aisle::Baby, "!bebe, panal, toallita, chupete, leche de formula, potito"),
    (Aisle::Pets, "comida para perros, comida para gatos, comida de perro, comida de gato, pienso, arena para gatos, arena de gato, arena, chuches para perros, alpiste"),
];

const FR: Words = [
    (Aisle::Produce, "fruit, legume, pomme, banane, orange, citron, citron vert, raisin, fraise, myrtille, framboise, mure, cerise, peche, poire, prune, mangue, ananas, melon, pasteque, kiwi, avocat, pamplemousse, mandarine, clementine, grenade, figue, nectarine, abricot, tomate, pomme de terre, patate, patate douce, oignon, echalote, ail, carotte, concombre, poivron, brocoli, chou, chou fleur, chou-fleur, salade, laitue, epinard, champignon, courgette, aubergine, celeri, poireau, radis, betterave, asperge, haricot vert, petit pois, courge, potiron, citrouille, gingembre, piment, herbe, basilic, persil, coriandre, menthe, aneth, thym, romarin, ciboulette, roquette, endive, artichaut, navet, panais, fenouil, mache, fleur, tofu, houmous"),
    (Aisle::Bakery, "pain, pain de mie, baguette, brioche, croissant, pain au chocolat, chocolatine, gateau, tarte, toast, tortilla, wrap, pain burger, viennoiserie, muffin, biscotte, donut, beignet, pain pita, madeleine, petit pain"),
    (Aisle::Dairy, "lait, fromage, beurre, yaourt, yogourt, oeuf, creme, creme fraiche, creme liquide, fromage blanc, fromage rape, gruyere, emmental, comte, camembert, brie, chevre, mozzarella, parmesan, feta, ricotta, mascarpone, margarine, kefir, lait d'avoine, lait d'amande, lait de soja, petit suisse, skyr, roquefort, raclette, creme dessert"),
    (Aisle::Meat, "viande, poulet, boeuf, porc, jambon, lardon, bacon, saucisse, saucisson, merguez, chipolata, salami, dinde, agneau, veau, steak, steak hache, viande hachee, boulette, rosbif, roti, cote, escalope, charcuterie, pate de campagne, poisson, saumon, cabillaud, crevette, crabe, fruits de mer, moule, chorizo, rillettes, truite, filet, blanc de poulet, canard"),
    (Aisle::Frozen, "!surgele, !surgeles, !surgelee, !surgelees, !congele, glace, glacon, pizza, frites, sorbet, poisson pane, batonnets de poisson, nugget"),
    (Aisle::Pantry, "pates, spaghetti, macaroni, nouille, riz, farine, sucre, sucre vanille, sel, poivre, huile, huile d'olive, huile de tournesol, vinaigre, cereales, avoine, flocons d'avoine, muesli, soupe, bouillon, haricot, haricot rouge, haricot blanc, lentille, pois chiche, sauce tomate, concentre de tomate, coulis de tomate, sauce, sauce soja, ketchup, moutarde, mayonnaise, miel, confiture, beurre de cacahuete, nutella, pate a tartiner, sirop d'erable, epice, cannelle, paprika, cumin, origan, vanille, levure, bicarbonate, cacao, maizena, thon, sardine, olive, cornichon, mais, lait de coco, vinaigrette, chapelure, couscous, semoule, quinoa, boulgour, raisins secs, pesto, conserve, compote, curry, puree"),
    (Aisle::Snacks, "chocolat, tablette de chocolat, bonbon, chips, biscuit, gateau sec, cookie, gateaux aperitif, cacahuete, noix, amande, noix de cajou, noisette, pistache, popcorn, pop-corn, chewing-gum, chewing gum, barre de cereales, barre chocolatee, snack, caramel, bretzel, aperitif"),
    (Aisle::Drinks, "eau, eau gazeuse, jus, jus d'orange, jus de pomme, limonade, soda, cola, coca, coca cola, pepsi, biere, vin, vin rouge, vin blanc, rose, champagne, cidre, cafe, the, tisane, infusion, capsules de cafe, dosettes de cafe, boisson, sirop, gin, vodka, whisky, rhum, smoothie, tonic, chocolat en poudre, chocolat chaud, the glace"),
    (Aisle::Care, "shampoing, shampooing, apres-shampoing, savon, savon pour les mains, gel douche, dentifrice, brosse a dents, fil dentaire, bain de bouche, deodorant, rasoir, mousse a raser, creme hydratante, creme pour les mains, creme solaire, tampon, serviette hygienique, serviettes hygieniques, maquillage, baume a levres, coton-tige, coton, pansement, medicament, ibuprofene, paracetamol, doliprane, aspirine, vitamine, sirop pour la toux, mouchoir, gel, laque, vernis, preservatif, ordonnance"),
    (Aisle::Household, "papier toilette, papier wc, pq, essuie-tout, sopalin, serviette, serviette en papier, lessive, liquide vaisselle, pastilles lave-vaisselle, adoucissant, javel, eau de javel, nettoyant, eponge, sac poubelle, sacs poubelle, papier aluminium, papier alu, film alimentaire, papier cuisson, papier sulfurise, sac de congelation, pile, ampoule, bougie, allumette, briquet, balai, serpilliere, gant, desodorisant, desinfectant, scotch, charbon de bois, detachant, stylo, timbre, produit vaisselle"),
    (Aisle::Baby, "!bebe, couche, lingette, tetine, lait infantile, petit pot"),
    (Aisle::Pets, "croquettes, croquettes pour chien, croquettes pour chat, patee, patee pour chat, litiere, nourriture pour chien, nourriture pour chat, friandises pour chien"),
];

struct Table {
    words: HashMap<String, Aisle>,
    /// The phrases, each word without its plural s ("pommes de terre").
    phrases: HashMap<String, Aisle>,
    /// Decide wherever they are.
    strong: Vec<(String, Aisle)>,
    /// The thing itself comes first and what it's like after (French, Spanish); in English
    /// and German it's the other way round.
    head_first: bool,
    /// Words are joined ("Tomatensuppe"): their ends count too.
    compounds: bool,
}

/// The tables, the app's own language first ("pan" is bread in Spanish only).
fn tables() -> [&'static Table; 4] {
    static TABLES: OnceLock<[Table; 4]> = OnceLock::new();
    let all = TABLES.get_or_init(|| {
        let make = |src: &Words, head_first, compounds| {
            let mut t = Table { words: HashMap::new(), phrases: HashMap::new(), strong: Vec::new(), head_first, compounds };
            for (aisle, words) in src {
                for w in words.split(", ") {
                    match w.strip_prefix('!') {
                        Some(w) => t.strong.push((key(w), *aisle)),
                        None => {
                            let w = key(w);
                            if w.contains(' ') {
                                t.phrases.insert(singular(&w), *aisle);
                            }
                            t.words.insert(w, *aisle);
                        }
                    }
                }
            }
            t
        };
        [make(&EN, false, false), make(&DE, false, true), make(&ES, true, false), make(&FR, true, false)]
    });
    let first = match i18n::code() {
        "de" => 1,
        "es" => 2,
        "fr" => 3,
        _ => 0,
    };
    let mut order: Vec<&Table> = vec![&all[first]];
    order.extend(all.iter().enumerate().filter(|(i, _)| *i != first).map(|(_, t)| t));
    [order[0], order[1], order[2], order[3]]
}

fn singular(phrase: &str) -> String {
    phrase.split(' ').map(|w| if w.len() > 3 { w.trim_end_matches(['s', 'x']) } else { w }).collect::<Vec<_>>().join(" ")
}

impl Table {
    /// The phrase itself, or in the singular.
    fn get(&self, phrase: &str) -> Option<Aisle> {
        if let Some(a) = self.words.get(phrase) {
            return Some(*a);
        }
        if phrase.contains(' ') {
            return self.phrases.get(&singular(phrase)).copied();
        }
        if let Some(a) = phrase.strip_suffix("ies").and_then(|p| self.words.get(&format!("{p}y"))) {
            return Some(*a);
        }
        ["s", "es", "n", "en", "e", "x"]
            .iter()
            .filter_map(|end| phrase.strip_suffix(end))
            .filter(|p| p.len() >= 2)
            .find_map(|p| self.words.get(p).copied())
            // The table has the plural.
            .or_else(|| ["s", "n", "e"].iter().find_map(|end| self.words.get(&format!("{phrase}{end}")).copied()))
    }

    fn find(&self, words: &[&str]) -> Option<Aisle> {
        for (strong, aisle) in &self.strong {
            if words.iter().any(|w| w == strong || (self.compounds && strong.len() > 2 && w.starts_with(strong.as_str()))) {
                return Some(*aisle);
            }
        }
        // The longest phrase first ("peanut butter" before "butter").
        for len in (1..=words.len().min(5)).rev() {
            let mut at: Vec<usize> = (0..=words.len() - len).collect();
            if !self.head_first {
                at.reverse();
            }
            for i in at {
                let phrase = words[i..i + len].join(" ");
                if let Some(a) = self.get(&phrase) {
                    return Some(a);
                }
                if self.compounds && len == 1 {
                    // The longest end that's a word ("vollkornbrot": brot).
                    let ends = phrase.char_indices().map(|(i, _)| &phrase[i..]).skip(2).filter(|e| e.len() >= 3);
                    if let Some(a) = ends.filter(|e| e.len() > 3 || ["tee", "eis"].contains(e)).find_map(|e| self.get(e)) {
                        return Some(a);
                    }
                }
            }
        }
        None
    }
}

/// The aisle an item is likely in, from its name.
pub fn guess(name: &str) -> Aisle {
    let name = key(&split_quantity(name).0);
    let words: Vec<&str> = name.split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '-')).filter(|w| !w.is_empty()).take(12).collect();
    if words.is_empty() {
        return Aisle::Other;
    }
    // Whole words first in every language, before reading parts of it.
    let whole = words.join(" ");
    let tables = tables();
    tables.iter().find_map(|t| t.get(&whole)).or_else(|| tables.iter().find_map(|t| t.find(&words))).unwrap_or(Aisle::Other)
}

impl TaskList {
    /// Where an item is in this list: where it was put, or the likely aisle.
    pub fn aisle_of(&self, name: &str) -> Aisle {
        self.aisles.get(&key(name)).and_then(|id| Aisle::from_id(id)).unwrap_or_else(|| guess(name))
    }

    /// Remembers which aisle an item is in.
    pub fn move_to_aisle(&mut self, name: &str, aisle: Aisle) {
        let k = key(name);
        if guess(name) == aisle || k.chars().count() > MAX_NAME {
            self.aisles.remove(&k);
            return;
        }
        while self.aisles.len() >= MAX_MOVED && !self.aisles.contains_key(&k) {
            self.aisles.pop_first();
        }
        self.aisles.insert(k, aisle.id().to_string());
    }

    fn remember_bought(&mut self, name: &str, on: NaiveDate) {
        let k = key(name);
        if k.is_empty() || k.chars().count() > MAX_NAME {
            return;
        }
        match self.bought.iter_mut().find(|b| key(&b.name) == k) {
            Some(b) => {
                b.times = b.times.saturating_add(1);
                b.last = b.last.max(on);
                b.name = name.trim().to_string();
            }
            None => self.bought.push(Bought { name: name.trim().to_string(), times: 1, last: on }),
        }
        trim_bought(&mut self.bought);
    }
}

/// Most often first (the latest first among equals), so the rarest and oldest fall out.
fn trim_bought(bought: &mut Vec<Bought>) {
    if bought.len() > MAX_BOUGHT {
        // What was bought last is always kept: everything new has been bought once.
        bought.sort_by_key(|b| std::cmp::Reverse((b.last, b.times)));
        let mut rest = bought.split_off(MAX_BOUGHT / 4);
        rest.sort_by_key(|b| std::cmp::Reverse((b.times, b.last)));
        rest.truncate(MAX_BOUGHT - bought.len());
        bought.append(&mut rest);
    }
}

/// Both sides added to a list's memory since the last sync: everything from both (`ours`
/// wins where they differ). `None` for other fields.
pub fn merge_field(field: &str, ours: &Value, theirs: &Value) -> Option<Value> {
    match field {
        "bought" => {
            let read = |v: &Value| serde_json::from_value::<Vec<Bought>>(v.clone()).ok();
            let (mut all, theirs) = (read(ours)?, read(theirs)?);
            for t in theirs {
                match all.iter_mut().find(|b| key(&b.name) == key(&t.name)) {
                    Some(b) => {
                        b.times = b.times.max(t.times);
                        b.last = b.last.max(t.last);
                    }
                    None => all.push(t),
                }
            }
            trim_bought(&mut all);
            serde_json::to_value(all).ok()
        }
        "aisles" => {
            let read = |v: &Value| serde_json::from_value::<BTreeMap<String, String>>(v.clone()).ok();
            let (ours, mut all) = (read(ours)?, read(theirs)?);
            all.extend(ours);
            while all.len() > MAX_MOVED {
                all.pop_first();
            }
            serde_json::to_value(all).ok()
        }
        // Who's away from everyone's phone; and the counts of deleted chores (the larger one,
        // as both usually started from the same).
        "away" => {
            let read = |v: &Value| serde_json::from_value::<BTreeMap<String, NaiveDate>>(v.clone()).ok();
            let (ours, mut all) = (read(ours)?, read(theirs)?);
            all.extend(ours);
            serde_json::to_value(all).ok()
        }
        "kept" => {
            let read = |v: &Value| serde_json::from_value::<crate::fair::Kept>(v.clone()).ok();
            serde_json::to_value(crate::fair::merge_kept(read(ours)?, read(theirs)?)).ok()
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------- the list

/// What clearing the basket took away, to put it back.
#[derive(Debug, Clone)]
pub struct Cleared {
    pub list: Uuid,
    tasks: Vec<(usize, Task)>,
    bought: Vec<Bought>,
}

impl Store {
    pub fn is_shopping(&self, list: Uuid) -> bool {
        self.lists.iter().any(|l| l.id == list && l.is_shopping())
    }

    /// Adds what was typed ("Milk 2"). Something that's on the list already isn't added twice
    /// (its quantity changes if a new one was typed); something in the basket comes back out.
    pub fn add_item(&mut self, list: Uuid, text: &str, now: NaiveDateTime) -> Option<Uuid> {
        let (name, quantity) = split_quantity(text);
        self.add_named(list, &name, quantity, now)
    }

    /// The same with the quantity apart.
    pub fn add_named(&mut self, list: Uuid, name: &str, quantity: Option<String>, now: NaiveDateTime) -> Option<Uuid> {
        if name.trim().is_empty() {
            return None;
        }
        let k = key(name);
        let same = |t: &&mut Task| t.list_id == list && key(&t.title) == k;
        if let Some(t) = self.tasks.iter_mut().filter(|t| !t.done).find(same) {
            if quantity.is_some() {
                t.quantity = quantity;
            }
            return Some(t.id);
        }
        if let Some(t) = self.tasks.iter_mut().find(same) {
            let bought = t.completed_at.unwrap_or(now).date();
            t.done = false;
            t.completed_at = None;
            t.created = now;
            t.quantity = quantity;
            let (id, title) = (t.id, t.title.clone());
            if let Some(l) = self.lists.iter_mut().find(|l| l.id == list) {
                l.remember_bought(&title, bought);
            }
            return Some(id);
        }
        let mut task = Task::new(name, list, now);
        task.quantity = quantity;
        let id = task.id;
        self.tasks.insert(0, task);
        Some(id)
    }

    /// Empties the basket: its items go, and are remembered for next time.
    pub fn clear_basket(&mut self, list: Uuid, now: NaiveDateTime) -> Option<Cleared> {
        let bought = self.lists.iter().find(|l| l.id == list)?.bought.clone();
        let mut tasks = Vec::new();
        let mut i = 0;
        while i < self.tasks.len() {
            if self.tasks[i].list_id == list && self.tasks[i].done {
                // Its place once the ones before it are back.
                let at = i + tasks.len();
                tasks.push((at, self.tasks.remove(i)));
            } else {
                i += 1;
            }
        }
        if tasks.is_empty() {
            return None;
        }
        if let Some(l) = self.lists.iter_mut().find(|l| l.id == list) {
            for (_, t) in &tasks {
                l.remember_bought(&t.title, t.completed_at.unwrap_or(now).date());
            }
        }
        Some(Cleared { list, tasks, bought })
    }

    pub fn undo_clear(&mut self, cleared: Cleared) {
        if let Some(l) = self.lists.iter_mut().find(|l| l.id == cleared.list) {
            l.bought = cleared.bought;
        }
        for (at, t) in cleared.tasks {
            self.restore_task(at, t);
        }
    }

    /// Bought before and not on the list now, most often first. With something typed, only
    /// what starts with it (or has a word that does).
    pub fn buy_again(&self, list: Uuid, typed: &str) -> Vec<&Bought> {
        let Some(l) = self.lists.iter().find(|l| l.id == list) else { return Vec::new() };
        let typed = key(&split_typed(typed).0);
        let here: Vec<String> = self.tasks.iter().filter(|t| t.list_id == list && !t.done).map(|t| key(&t.title)).collect();
        let mut out: Vec<(&Bought, bool)> = l
            .bought
            .iter()
            .filter_map(|b| {
                let k = key(&b.name);
                let starts = k.starts_with(&typed);
                (!here.contains(&k) && (starts || k.split(' ').any(|w| w.starts_with(&typed)))).then_some((b, starts))
            })
            .collect();
        out.sort_by_key(|(b, starts)| (!starts, std::cmp::Reverse((b.times, b.last)), key(&b.name)));
        out.into_iter().map(|(b, _)| b).collect()
    }

    /// Stops suggesting something.
    pub fn forget_bought(&mut self, list: Uuid, name: &str) {
        if let Some(l) = self.lists.iter_mut().find(|l| l.id == list) {
            let k = key(name);
            l.bought.retain(|b| key(&b.name) != k);
        }
    }

    /// Puts tasks in the order `view` shows them: a shopping list by aisle, others as sorted.
    pub fn sort_for(&self, view: View, tasks: &mut [&Task]) {
        let list = match view {
            View::List(id) => self.lists.iter().find(|l| l.id == id && l.is_shopping()),
            _ => None,
        };
        match list {
            Some(l) => tasks.sort_by_cached_key(|t| (l.aisle_of(&t.title), key(&t.title))),
            None => sort_tasks(tasks, self.settings.sort),
        }
    }
}

/// Android: the widget's order of a shopping list (TasksWidgetService.java): its items' ids
/// and aisles, as JSON. RustDo's window may never have been open in this process.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_io_github_metman2013_rustdo_TasksWidgetService_byAisle<'a>(
    mut env: jni::JNIEnv<'a>,
    _class: jni::objects::JClass<'a>,
    tasks: jni::objects::JString<'a>,
    list: jni::objects::JString<'a>,
    locale: jni::objects::JString<'a>,
) -> jni::sys::jstring {
    let mut text = |s: &jni::objects::JString| env.get_string(s).map(String::from).unwrap_or_default();
    let (tasks, list, locale) = (text(&tasks), text(&list), text(&locale));
    let rows = std::panic::catch_unwind(|| {
        let store = crate::storage::parse_backup(&std::fs::read(tasks).ok()?).ok()?;
        crate::i18n::set_with(store.settings.language, Some(&locale));
        Some(store.by_aisle(list.parse().ok()?))
    });
    let json = serde_json::to_string(&rows.ok().flatten().unwrap_or_default()).unwrap_or_else(|_| "[]".into());
    env.new_string(json).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

impl Store {
    /// A shopping list's open items in order, each with its aisle's name.
    pub fn by_aisle(&self, list: Uuid) -> Vec<(Uuid, String)> {
        let Some(l) = self.lists.iter().find(|l| l.id == list) else { return Vec::new() };
        let mut items: Vec<&Task> = self.tasks.iter().filter(|t| t.list_id == list && !t.done).collect();
        self.sort_for(View::List(list), &mut items);
        items.iter().map(|t| (t.id, l.aisle_of(&t.title).label().to_string())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::tests_now as now;

    #[test]
    fn reads_quantities() {
        for (typed, name, quantity) in [
            ("Milk", "Milk", ""),
            ("Milk 2", "Milk", "2"),
            ("2 milk", "Milk", "2"),
            ("2x milk", "Milk", "2"),
            ("2 x milk", "Milk", "2"),
            ("milk x2", "milk", "2"),
            ("milk x 2", "milk", "2"),
            ("500 g flour", "Flour", "500 g"),
            ("500g flour", "Flour", "500 g"),
            ("flour 500 g", "flour", "500 g"),
            ("Flour 1.5kg", "Flour", "1.5 kg"),
            ("2 packs of crisps", "Crisps", "2 packs"),
            ("500 g de farine", "Farine", "500 g"),
            ("1 l d'eau", "Eau", "1 l"),
            ("1,5 l Milch", "Milch", "1,5 l"),
            ("6 Flaschen Wasser", "Wasser", "6 Flaschen"),
            ("½ Brot", "Brot", "½"),
            ("7 Up", "7 Up", ""),
            ("12", "12", ""),
            ("100% juice", "100% juice", ""),
            ("Coke Zero", "Coke Zero", ""),
            ("2 kg", "2 kg", ""),
        ] {
            let (n, q) = split_quantity(typed);
            assert_eq!((n.as_str(), q.as_deref().unwrap_or("")), (name, quantity), "{typed}");
        }
    }

    #[test]
    fn guesses_aisles_in_four_languages() {
        use Aisle::*;
        for (name, aisle) in [
            ("Milk", Dairy),
            ("Eggs", Dairy),
            ("Strawberries", Produce),
            ("Tomatoes", Produce),
            ("Apple juice", Drinks),
            ("Chocolate milk", Dairy),
            ("Milk chocolate", Snacks),
            ("Peanut butter", Pantry),
            ("Frozen peas", Frozen),
            ("Canned tomatoes", Pantry),
            ("Dog food", Pets),
            ("Toilet paper", Household),
            ("Chicken breasts", Meat),
            ("Toothpaste", Care),
            ("Diapers", Baby),
            ("Ice cream", Frozen),
            ("Organic whole milk", Dairy),
            ("Äpfel", Produce),
            ("Vollkornbrot", Bakery),
            ("Tomatensuppe", Pantry),
            ("Apfelsaft", Drinks),
            ("Frischkäse", Dairy),
            ("Eier", Dairy),
            ("Klopapier", Household),
            ("Katzenfutter", Pets),
            ("Tiefkühlerbsen", Frozen),
            ("Hähnchenschenkel", Other),
            ("Leche entera", Dairy),
            ("Pan", Bakery),
            ("Zumo de naranja", Drinks),
            ("Papel higiénico", Household),
            ("Pechugas de pollo", Meat),
            ("Pommes de terre", Produce),
            ("Jus de pomme", Drinks),
            ("Pâtes", Pantry),
            ("Œufs", Dairy),
            ("Crème fraîche", Dairy),
            ("Petits pois surgelés", Frozen),
            ("Lessive", Household),
            ("Birthday card", Other),
            ("Milk 2", Dairy),
        ] {
            assert_eq!(guess(name), aisle, "{name}");
        }
    }

    fn store() -> (Store, Uuid) {
        let mut s = Store::default();
        let list = s.add_list("Groceries").unwrap();
        s.lists.iter_mut().find(|l| l.id == list).unwrap().shopping = true;
        (s, list)
    }

    #[test]
    fn items_arent_added_twice_and_come_back_out_of_the_basket() {
        let (mut s, list) = store();
        let milk = s.add_task("Milk", View::List(list), now()).unwrap();
        assert_eq!(s.add_task("2 milk", View::List(list), now()), Some(milk));
        assert_eq!(s.task(milk).unwrap().quantity.as_deref(), Some("2"));
        assert_eq!(s.task(milk).unwrap().label(), "Milk (2)");
        s.set_done(milk, true, now());
        assert_eq!(s.add_task("milk", View::List(list), now()), Some(milk));
        let t = s.task(milk).unwrap();
        assert!(!t.done && t.quantity.is_none());
        // It had been bought, so that counts.
        assert_eq!(s.lists.iter().find(|l| l.id == list).unwrap().bought[0].times, 1);
    }

    #[test]
    fn clearing_the_basket_remembers_and_can_be_undone() {
        let (mut s, list) = store();
        for _ in 0..2 {
            for name in ["Milk", "Bread"] {
                let id = s.add_item(list, name, now()).unwrap();
                s.set_done(id, true, now());
            }
            s.clear_basket(list, now()).unwrap();
        }
        let eggs = s.add_item(list, "Eggs 12", now()).unwrap();
        s.set_done(eggs, true, now());
        s.add_item(list, "Bread", now()).unwrap();
        let before = s.clone();
        let cleared = s.clear_basket(list, now()).unwrap();
        assert_eq!(s.tasks.iter().filter(|t| t.list_id == list).count(), 1);
        let names = |s: &Store, typed: &str| s.buy_again(list, typed).iter().map(|b| b.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(&s, ""), ["Milk", "Eggs"], "bread is on the list");
        assert_eq!(names(&s, "eg"), ["Eggs"]);
        assert_eq!(names(&s, "2 m"), ["Milk"]);
        assert!(names(&s, "x").is_empty());
        s.undo_clear(cleared);
        assert_eq!((&s.tasks, &s.lists), (&before.tasks, &before.lists));
        s.forget_bought(list, "milk");
        assert!(names(&s, "milk").is_empty());
        // Nothing in it: nothing to clear.
        s.set_done(eggs, false, now());
        assert!(s.clear_basket(list, now()).is_none());
    }

    #[test]
    fn moved_items_are_remembered_and_sorted_by_aisle() {
        let (mut s, list) = store();
        for n in ["Toilet paper", "Widget", "Bread", "Apples"] {
            s.add_item(list, n, now());
        }
        s.lists.iter_mut().find(|l| l.id == list).unwrap().move_to_aisle("widget", Aisle::Produce);
        let mut tasks: Vec<&Task> = s.tasks.iter().filter(|t| t.list_id == list).collect();
        s.sort_for(View::List(list), &mut tasks);
        assert_eq!(tasks.iter().map(|t| t.title.as_str()).collect::<Vec<_>>(), ["Apples", "Widget", "Bread", "Toilet paper"]);
        let l = s.lists.iter_mut().find(|l| l.id == list).unwrap();
        // Back where it's guessed: nothing to remember.
        l.move_to_aisle("Widget", Aisle::Other);
        assert!(l.aisles.is_empty());
    }

    #[test]
    fn the_memory_stays_small() {
        let (mut s, list) = store();
        let l = s.lists.iter_mut().find(|l| l.id == list).unwrap();
        let day = now().date();
        for _ in 0..3 {
            l.remember_bought("Milk", day);
        }
        for i in 0..500 {
            let name = format!("{i} {}", "ä".repeat(MAX_NAME - 4));
            l.remember_bought(&name, day + chrono::Duration::days(i));
            l.move_to_aisle(&name, Aisle::Care);
        }
        assert_eq!(l.bought.len(), MAX_BOUGHT);
        assert!(l.bought.iter().any(|b| b.name == "Milk"), "what's bought often stays");
        assert!(l.bought.iter().any(|b| b.name.starts_with("499 ")), "and what was bought last");
        // Encrypted it's a third longer; sharing takes 64 KB.
        let size = serde_json::to_string(&l.shared_data()).unwrap().len();
        assert!(size * 4 / 3 + 200 < 64 * 1024, "{size}");
    }

    #[test]
    fn the_widget_gets_open_items_by_aisle() {
        let mut s = Store::new();
        let list = s.add_list("Food").unwrap();
        s.lists.iter_mut().find(|l| l.id == list).unwrap().shopping = true;
        for name in ["Milk", "Apples", "Bread"] {
            s.add_task(name, View::List(list), "2027-01-04T09:00:00".parse().unwrap()).unwrap();
        }
        let done = s.add_task("Carrots", View::List(list), "2027-01-04T09:00:00".parse().unwrap()).unwrap();
        s.task_mut(done).unwrap().done = true;
        let rows = s.by_aisle(list);
        let titles: Vec<&str> = rows.iter().map(|(id, _)| s.task(*id).unwrap().title.as_str()).collect();
        assert_eq!(titles, ["Apples", "Bread", "Milk"]);
        assert_eq!(rows[0].1, Aisle::Produce.label());
    }
}
