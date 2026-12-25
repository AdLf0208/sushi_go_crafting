//! The `combine_amount` crafting recipe: the jar's code-defined
//! `CombineAmountItemRecipe` as a real crafting serializer.
//!
//! The jar's `data/sushigocrafting/recipe/combine_amount.json` is
//! `{"type": "sushigocrafting:amount_combine_recipe"}` and its class is a
//! `CustomRecipe`, whose recipe type is `minecraft:crafting`: two matching
//! `AmountItem` stacks anywhere in a crafting grid give one stack of their
//! capped sum. This file registers that serializer (the same
//! [`crate::runtime::grid_combine`] rule the cooler box's tick uses) and is the
//! reason the recipe file can be carried at all: an unregistered serializer
//! refuses the whole recipe load.

use mod_api::{CraftingGrid, CraftingRecipeCodec, CraftingRecipeKind, ItemKey, ItemStack};

use crate::board::{amount_stack_of, stack_amount};
use crate::runtime::grid_combine;

/// The serializer id the jar's `combine_amount.json` names
/// (`SushiContent.RecipeSerializers.COMBINE_AMOUNT`).
pub(crate) const SERIALIZER: &str = "sushigocrafting:amount_combine_recipe";

/// One grid cell as the pure rule reads it: the `AmountItem`'s id, stack count
/// and amount, or `None` for an empty cell.
type Cell = Option<(&'static str, u32, u32)>;

/// The jar's `CombineAmountItemRecipe` as a crafting kind.
///
/// The callbacks get no host, so the `maxCombineAmount` table is resolved once
/// at registration (item key, id, cap): a grid stack is an `AmountItem` exactly
/// when its key is in it, and `assemble` can build the result stack from the
/// key without naming the item again.
pub(crate) struct CombineAmount {
    caps: Vec<(ItemKey, &'static str, u32)>,
}

impl CombineAmount {
    pub(crate) fn new(caps: Vec<(ItemKey, &'static str, u32)>) -> Self {
        Self { caps }
    }

    /// An `AmountItem`'s id and `maxCombineAmount`, or `None` for any other item.
    fn cap(&self, key: ItemKey) -> Option<(&'static str, u32)> {
        self.caps
            .iter()
            .find(|(cap_key, _, _)| *cap_key == key)
            .map(|(_, id, max)| (*id, *max))
    }

    /// The grid as the pure rule's cells. `None` when a filled cell holds
    /// something that is not an `AmountItem`: upstream's `stackMatches`
    /// refuses such a grid too.
    fn cells(&self, grid: &CraftingGrid) -> Option<Vec<Cell>> {
        grid.cells
            .iter()
            .map(|cell| match cell {
                None => Some(None),
                Some(stack) => {
                    let (id, _) = self.cap(stack.item())?;
                    Some(Some((id, stack.count(), stack_amount(stack))))
                }
            })
            .collect()
    }
}

impl CraftingRecipeKind for CombineAmount {
    type Value = ();

    fn codec(&self) -> Option<CraftingRecipeCodec<()>> {
        Some(CraftingRecipeCodec::wire())
    }

    /// The jar's serializer reads only the optional `category`, which no rule
    /// here depends on: any JSON object is the one value, anything else is
    /// refused.
    fn decode(&self, json: &str) -> Result<(), String> {
        let trimmed = json.trim();
        if trimmed.starts_with('{') && trimmed.ends_with('}') {
            Ok(())
        } else {
            Err(format!(
                "combine_amount expects a JSON object, got {trimmed}"
            ))
        }
    }

    fn write(&self, _value: &()) -> Result<String, String> {
        Ok("{}".to_owned())
    }

    fn matches(&self, _value: &(), grid: CraftingGrid) -> bool {
        self.cells(&grid)
            .is_some_and(|cells| grid_combine(&cells).is_some())
    }

    fn assemble(&self, _value: &(), grid: CraftingGrid) -> Option<ItemStack> {
        let cells = self.cells(&grid)?;
        let (id, amount) = grid_combine(&cells)?;
        let cap = self.caps.iter().find(|(_, cap_id, _)| *cap_id == id)?;
        amount_stack_of(cap.0, amount)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_serializer_reads_any_recipe_object_and_writes_an_empty_one() {
        let kind = CombineAmount::new(Vec::new());
        assert_eq!(kind.decode("{}"), Ok(()));
        assert_eq!(kind.decode(r#" {"category": "misc"} "#), Ok(()));
        assert!(kind.decode("[]").is_err(), "a recipe is an object");
        assert_eq!(kind.write(&()), Ok("{}".to_owned()));
    }
}
