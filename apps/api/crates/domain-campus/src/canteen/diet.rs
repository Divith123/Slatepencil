//! What a person must not, or will not, eat, and whether a dish is fit for them.
//!
//! This is the one place that decides it: the counter asks it before taking a sale, and the server
//! asks it again before recording one, so the screen and the till cannot disagree. Nothing here can
//! be overridden by whoever is serving: a dish that is not fit is not sold.

/// The allergens a dish must declare. Fixed, so a spelling can never hide one.
pub const ALLERGENS: [&str; 10] = [
    "peanuts",
    "tree_nuts",
    "milk",
    "eggs",
    "gluten",
    "soy",
    "fish",
    "shellfish",
    "sesame",
    "mustard",
];

/// Ways of eating a dish has to meet, for reasons of health, faith or conscience.
pub const DIETS: [&str; 6] = ["vegetarian", "vegan", "jain", "halal", "no_pork", "no_beef"];

/// The label of an allergen, as the screens print it.
///
/// ```
/// use domain_campus::canteen::allergen_label;
///
/// assert_eq!(allergen_label("tree_nuts"), Some("Tree nuts"));
/// assert_eq!(allergen_label("pollen"), None);
/// ```
#[must_use]
pub fn allergen_label(allergen: &str) -> Option<&'static str> {
    Some(match allergen {
        "peanuts" => "Peanuts",
        "tree_nuts" => "Tree nuts",
        "milk" => "Milk",
        "eggs" => "Eggs",
        "gluten" => "Gluten",
        "soy" => "Soy",
        "fish" => "Fish",
        "shellfish" => "Shellfish",
        "sesame" => "Sesame",
        "mustard" => "Mustard",
        _ => return None,
    })
}

/// The tags on a dish that meet each diet. A vegan dish is vegetarian, and so is a Jain one; a halal
/// dish has no pork. Nothing else is assumed: a vegetarian dish is not vegan, and a halal dish may
/// well hold beef.
fn met_by(diet: &str) -> &'static [&'static str] {
    match diet {
        "vegetarian" => &["vegetarian", "vegan", "jain"],
        "vegan" => &["vegan"],
        "jain" => &["jain"],
        "halal" => &["halal"],
        "no_pork" => &["no_pork", "halal"],
        "no_beef" => &["no_beef"],
        _ => &[],
    }
}

fn diet_refusal(diet: &str) -> Option<&'static str> {
    Some(match diet {
        "vegetarian" => "is not vegetarian",
        "vegan" => "is not vegan",
        "jain" => "is not Jain",
        "halal" => "is not halal",
        "no_pork" => "is not marked as free of pork",
        "no_beef" => "is not marked as free of beef",
        _ => return None,
    })
}

/// A list kept to the allowed values, each once, in the order they are defined.
///
/// ```
/// use domain_campus::canteen::{tidy_list, DIETS};
///
/// let sent = ["vegan".to_owned(), "nonsense".to_owned(), "vegetarian".to_owned(), "vegan".to_owned()];
/// assert_eq!(tidy_list(&DIETS, &sent), ["vegetarian", "vegan"]);
/// ```
#[must_use]
pub fn tidy_list(allowed: &[&str], values: &[String]) -> Vec<String> {
    allowed
        .iter()
        .filter(|one| values.iter().any(|v| v == *one))
        .map(|one| (*one).to_owned())
        .collect()
}

/// What a dish says about itself. A dish nobody has checked says nothing that can be trusted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DishDiet {
    /// Allergens the dish declares.
    pub allergens: Vec<String>,
    /// Diets the dish meets.
    pub diets: Vec<String>,
    /// Whether someone has gone through the ingredients and set the two lists above.
    pub checked: bool,
}

/// What a person's record says they must avoid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonDiet {
    /// Allergens they must not eat.
    pub allergens: Vec<String>,
    /// Diets they follow.
    pub diets: Vec<String>,
}

/// Why a dish cannot be served to a person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DietBlock {
    /// The dish contains something they must not eat.
    Allergen(String),
    /// The dish does not meet a diet they follow.
    Diet(String),
    /// Nobody has checked the dish's ingredients.
    Unchecked,
}

/// Whether a record asks for anything at all.
///
/// ```
/// use domain_campus::canteen::{has_diet_needs, PersonDiet};
///
/// let none = PersonDiet { allergens: vec![], diets: vec![] };
/// assert!(!has_diet_needs(Some(&none)));
/// assert!(!has_diet_needs(None));
/// ```
#[must_use]
pub fn has_diet_needs(person: Option<&PersonDiet>) -> bool {
    person.is_some_and(|p| !p.allergens.is_empty() || !p.diets.is_empty())
}

/// Everything that stops a dish being served to a person; empty when it is fit. Someone with no
/// needs on record can have anything. Someone with needs can have only a dish whose ingredients
/// have been checked, because "nobody wrote down that it has nuts" is not the same as "it has no
/// nuts".
///
/// A diet the table does not know is met by nothing and is described by nothing, so it is left out:
/// the record can only hold the diets [`DIETS`] names, since every write goes through
/// [`tidy_list`].
///
/// ```
/// use domain_campus::canteen::{diet_blocks, DietBlock, DishDiet, PersonDiet};
///
/// let person = PersonDiet { allergens: vec!["peanuts".into()], diets: vec!["vegan".into()] };
/// let dish = DishDiet { allergens: vec!["peanuts".into()], diets: vec!["vegetarian".into()], checked: true };
/// assert_eq!(
///     diet_blocks(Some(&person), &dish),
///     [DietBlock::Allergen("peanuts".into()), DietBlock::Diet("vegan".into())]
/// );
/// let unchecked = DishDiet { checked: false, ..dish };
/// assert_eq!(diet_blocks(Some(&person), &unchecked), [DietBlock::Unchecked]);
/// assert!(diet_blocks(None, &unchecked).is_empty());
/// ```
#[must_use]
pub fn diet_blocks(person: Option<&PersonDiet>, dish: &DishDiet) -> Vec<DietBlock> {
    let Some(person) = person.filter(|p| has_diet_needs(Some(p))) else {
        return Vec::new();
    };
    if !dish.checked {
        return vec![DietBlock::Unchecked];
    }
    let mut blocks = Vec::new();
    for allergen in &person.allergens {
        if dish.allergens.contains(allergen) {
            blocks.push(DietBlock::Allergen(allergen.clone()));
        }
    }
    for diet in &person.diets {
        if diet_refusal(diet).is_some()
            && !met_by(diet)
                .iter()
                .any(|tag| dish.diets.iter().any(|d| d == tag))
        {
            blocks.push(DietBlock::Diet(diet.clone()));
        }
    }
    blocks
}

/// One reason in words, for the person at the counter.
///
/// ```
/// use domain_campus::canteen::{describe_block, DietBlock};
///
/// assert_eq!(describe_block(&DietBlock::Allergen("tree_nuts".into())), "contains tree nuts");
/// assert_eq!(describe_block(&DietBlock::Diet("jain".into())), "is not Jain");
/// assert_eq!(describe_block(&DietBlock::Unchecked), "has not had its ingredients checked");
/// ```
#[must_use]
pub fn describe_block(block: &DietBlock) -> String {
    match block {
        DietBlock::Allergen(a) => format!(
            "contains {}",
            allergen_label(a).unwrap_or_default().to_lowercase()
        ),
        DietBlock::Diet(d) => diet_refusal(d).unwrap_or_default().to_owned(),
        DietBlock::Unchecked => "has not had its ingredients checked".to_owned(),
    }
}

/// The whole refusal as a sentence: "Peanut slice contains peanuts and is not vegan."
///
/// ```
/// use domain_campus::canteen::{block_sentence, DietBlock};
///
/// let blocks = [DietBlock::Allergen("peanuts".into()), DietBlock::Diet("vegan".into())];
/// assert_eq!(block_sentence("Peanut slice", &blocks), "Peanut slice contains peanuts and is not vegan.");
/// assert_eq!(block_sentence("Tea", &[]), "");
/// ```
#[must_use]
pub fn block_sentence(dish_name: &str, blocks: &[DietBlock]) -> String {
    let mut reasons: Vec<String> = blocks.iter().map(describe_block).collect();
    let Some(last) = reasons.pop() else {
        return String::new();
    };
    let joined = if reasons.is_empty() {
        last
    } else {
        format!("{} and {last}", reasons.join(", "))
    };
    format!("{dish_name} {joined}.")
}
