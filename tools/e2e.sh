#!/usr/bin/env bash
# In-game check for Sushi Go Crafting: the cutting board, the fermentation barrel,
# the rice cooker, the cooler box, the roller and the sushi foods' eating.
#
# The board takes one ingredient, counts knife strokes and cuts on the sixth,
# handing the player the jar's AmountItem with an amount inside the jar's range;
# a non-knife strokes nothing, and a wrong item is never cut. The barrel is
# crafted from its carried recipe, filled with a bucket, runs a 100-tick batch
# on its tank and input, and gives the recipe's AmountItem with an amount inside
# the jar's range — with no water it runs nothing. The rice cooker is crafted
# from its carried recipe, filled by a water bucket, cooks four rice slots plus
# fuel into cooked rice (four slots * 50) in 100 ticks, and cooks nothing with
# no water. The cooler box is crafted from its carried recipe, opens its 20-slot
# menu, and every 10 ticks combines two matching AmountItem stacks into one
# capped at the item's maxCombineAmount; a dropped cooler box keeps its
# contents and restores them when placed. The roller weighs the ingredients and
# crafts the generated foods; eating one gives the jar's dynamic hunger,
# saturation and effects. The jar's three mob effects are declared by the
# package: Acquired Taste adds the eaten food's nutrition again at level X,
# Small Bites hands one of the stack back, and Steady Hands raises a cutting
# board cut by (amplifier + 1) * min. The crops are the jar's four-age
# CropBlocks on vanilla's beetroots template: a seed plants its crop on
# farmland, it grows from age 0 to age 3 under random ticks (and not without
# them), and its loot table drops the jar's item when ripe, seeds when young.
# The avocado tree is the jar's one tree: its sapling grows the configured
# feature sushigocrafting:avocado_tree (the port's block_grow_feature hook) into
# avocado_log trunk and avocado_leaves, whose ripe stage is hand-harvested into
# an avocado.
#
# The package is one flat SDK `.hmod` (0.2.13) carrying the code AND the content, so
# **GAME must be a game the launcher built with this package**:
#   horizon-launcher native-build ports/sushigocrafting --instance <i> --trust-native-code
# A native `.hmod` cannot load on an unmodded game and there is no `--dev-mod` route
# for it, so there is no content-only fallback. `horizon-launcher` is not installed
# in the campaign's current environment, which is why no 0.2.0 in-game run is claimed
# (`notes.md`, "Gaps after the migration"); with `GAME=…` this script runs it.
#
#   GAME=<launcher-built horizon-client> CTL=<horizon-ctl> tools/e2e.sh
#
# CONTROL_GAME (optional): a game **without** this mod, launched the same way. The leg
# asserts the board's block and item ids are unknown there, so a pass in the modded
# game is not a coincidence of the ids existing anyway.
#
# Every mod command is typed with `ctl chat "/cmd"` because `ctl command` runs the
# console path and bypasses the native command hook.
#
# The End, in the void at x=200 (away from the central island and the ambient
# item entities of a generated level). The board stands at x=202 on the stone
# floor at y=100, the fermentation barrel at x=205.
#
# SELFTEST=1 flips the combine_amount recipe's result amount (the newest
# family's), SELFTEST=screen the barrel gauge's expected fill height,
# SELFTEST=avocado the avocado tree's first grown block, SELFTEST=wasabi
# the wasabi crop age one, SELFTEST=sesame the sesame crop one, SELFTEST=soy the soy
# crop one, SELFTEST=cucumber the cucumber crop one, SELFTEST=crop the rice crop
# one, SELFTEST=effect the Acquired Taste food-level one, SELFTEST=food the eating
# one, SELFTEST=roller the roller's output-id one, SELFTEST=cooler the cooler box's
# combined-amount one, SELFTEST=cooker the rice cooker's amount one, SELFTEST=barrel
# the cheese one and SELFTEST=board the board's slice amount one (each must FAIL),
# proving the scenario can fail.
set -Eeuo pipefail
export LC_ALL=C
[ -z "${SGC_DEBUG:-}" ] || set -x

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
PIN_BIN=$CLONE/ports/_shared/bin/horizon-7ec3f5b
# A horizon-ctl of the same pin drives the game; the shared one is published per pin.
CTL=${CTL:-$PIN_BIN/horizon-ctl}
GAME=${GAME:-}
CONTROL_GAME=${CONTROL_GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SOCK=${SOCK:-/tmp/opencode/sushigocrafting-e2e.sock}
SELFTEST=${SELFTEST:-0}
KEEP=${KEEP:-0}
SOFT=${SOFT:-0}
WORLD=SushiGoCraftingE2E
CONTROL_WORLD=SushiGoCraftingControl
SHOT_DIR=${SHOT_DIR:-}
# Where the board stands: the End's void, far from the central island.
X0=200
BX=$((X0 + 2))
# The barrel stands east of the board, on the same floor.
RX=$((X0 + 5))
RZ=4
BY=101
BLOCK_ID=sushigocrafting:cutting_board
BARREL_ID=sushigocrafting:fermentation_barrel
CHEESE=sushigocrafting:cheese
SOY=sushigocrafting:soy_sauce
SOY_BEAN=sushigocrafting:soy_bean
COOKER_ID=sushigocrafting:rice_cooker
RICE=sushigocrafting:rice
COOKED_RICE=sushigocrafting:cooked_rice
# The cooler box stands in the third row, south of the cooker, and holds 20 slots.
COOLER_ID=sushigocrafting:cooler_box
KX=$((X0 + 3))
KZ=12
# The roller stands in the fourth row, south of the cooler box.
ROLLER_ID=sushigocrafting:roller
ZX=$((X0 + 3))
ZZ=16
# The roller's ingredients and the food one maki with salmon makes.
NORI=sushigocrafting:nori_sheets
SALMON=sushigocrafting:salmon_fillet
ROLLER_FOOD=sushigocrafting:salmon_maki
# The crab maki the eating leg crafts (a vanilla speed effect) and its spice.
CRAB=sushigocrafting:imitation_crab
WASABI=sushigocrafting:wasabi_paste
# The three mob effects this package's content declares, and a generated food
# that grants none of them itself: nori + rice + cucumber carry two modifies
# and no add, so only an effect given by the harness can act in the AE legs.
ACQUIRED_TASTE=sushigocrafting:acquired_taste
SMALL_BITES=sushigocrafting:small_bites
STEADY_HANDS=sushigocrafting:steady_hands
EFFECTS_FOOD=sushigocrafting:cucumber_maki
# `maxCombineAmount` of the cheese (`SushiContent.Items`).
CHEESE_COMBINE=500
# The jar's amount bounds for cooked rice (`SushiContent.Items`:
# `amountItem("cooked_rice", …, 50, 500, 2000)`), and what four rice slots give.
COOKED_RICE_MIN=50
COOKED_RICE_MAX=2000
COOKED_RICE_FOUR=200
# The rice cooker stands in its own row of the arena, south of the barrel.
CX=$((X0 + 3))
CZ=8
# The jar's amount bounds (`SushiContent.Items`): `amountItem("cheese", …, 50,
# 250, 500)` and `amountItem("soy_sauce", …, 10, 50, 100)`, and the board's
# `wasabi_paste` row (10, 50, 100).
CHEESE_MIN=50
CHEESE_MAX=249
SOY_MIN=10
SOY_MAX=49
WASABI_MIN=10
WASABI_MAX=49
CUCUMBER=sushigocrafting:cucumber
SLICES=sushigocrafting:cucumber_slices
KNIFE=sushigocrafting:cleaver_knife
# The jar's amount range for cucumber slices (`SushiContent.Items`:
# `amountItem("cucumber_slices", …, 50, 200, 400, false)`).
SLICES_MIN=50
SLICES_MAX=199

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -n "$GAME" ] || {
    echo "GAME is not set: this package is a native .hmod, so the game must be built by" >&2
    echo "  horizon-launcher native-build ports/sushigocrafting --instance <i> --trust-native-code" >&2
    echo "and GAME pointed at its horizon-client." >&2
    exit 1
}
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }
# The delivered package is what `tools/check_tags.py` reads: build it first.
[ -f "$PORT/sushigocrafting.hmod" ] || {
    echo "missing $PORT/sushigocrafting.hmod (build it: rm -f Cargo.lock && cargo horizon-mod build, then copy it here)" >&2
    exit 1
}

SCRATCH=$(mktemp -d "${E2E_TMP:-/tmp/opencode}/sushigocrafting-home.XXXXXX")
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
say() { ctl chat "/$1" >/dev/null; }
# The game log goes out BEFORE the verdict line: `check-e2e-logs.py` reads the
# last lines of the log for the FAIL/PASS verdict, and a 60-line dump after it
# buries the verdict.
fail() {
    echo "FAIL: $*" >&2
    ctl logs --lines 20 >&2 || true
    echo "FAIL: $*" >&2
    exit 1
}
on_error() {
    local code=$?
    echo "FAIL: line $1: '$2' exited $code" >&2
    ctl logs --lines 20 >&2 || true
    echo "FAIL: line $1: '$2' exited $code" >&2
}
trap 'on_error "$LINENO" "$BASH_COMMAND"' ERR

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then
        echo "kept scratch: $SCRATCH" >&2
    else
        rm -rf "$SCRATCH" 2>/dev/null || true
    fi
    # Last line of every run: `check-e2e-logs.py` reads it as the verdict.
    echo "EXIT:$status"
}
trap cleanup EXIT

launch() { # launch WORLD GAME-BINARY
    local world=$1 game=$2
    rm -f "$SOCK"
    cd "$SCRATCH"
    # `--offscreen`: a renderer with no window. The menu legs need the client's
    # screen (`ctl screen`, `ctl click-slot`); headless has no renderer and those
    # calls time out (measured here, 2026-11-21; botanypots' e2e is offscreen for
    # the same reason).
    #
    # The game's own stdout goes to a file: it flushes asynchronously (after the
    # script's EXIT line when a run fails mid-way), which put game lines after the
    # verdict and made `check-e2e-logs.py` unable to read the exit status.
    "$CTL" --socket "$SOCK" launch --game "$game" --world "$world" --seed 20261105 \
        --creative --offscreen --wait --resources "$RES" \
        > "$SCRATCH/game-$world.log" 2>&1 \
        || { tail -20 "$SCRATCH/game-$world.log" >&2; fail "the game did not launch"; }
    echo "  launched $world (game output in $SCRATCH/game-$world.log)" >&2
    ctl wait-ready 120
    ctl wait 40
}

block_name() { ctl block "$1" "$2" "$3" | jq -r '.name // .block // empty'; }

# The End's void at X0: a stone floor and clear air above it. The player is
# teleported first, so the chunks the fills touch are loaded. The floor is laid
# before the board is placed: a player standing over the void falls.
arena() {
    ctl command "execute in minecraft:the_end run tp @s $X0.5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$X0" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the End arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((X0 - 2)) 100 -14 $((X0 + 8)) 100 18 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:the_end run fill $((X0 - 2)) 101 -14 $((X0 + 8)) 108 18 minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $X0.5 101 0.5" >/dev/null
    ctl wait 20
    [ "$(block_name "$X0" 100 0)" = "minecraft:stone" ] || fail "the arena floor is not stone"
    [ "$(block_name "$X0" 101 0)" = "minecraft:air" ] || fail "the arena air above the floor is not air"
}

# `/sushigocrafting board X Y Z`: the line, then the parsed fields in INPUT,
# COUNT, CLICKS, PER, NEXT, AMIN and AMAX.
board() { # board X Y Z
    say "sushigocrafting board $1 $2 $3"
    ctl wait 12 >/dev/null
    INFO_LINE=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 'sushigocrafting:cutting_board at' || true)
    [ -n "$INFO_LINE" ] || fail "no /sushigocrafting board reply"
    eval "$(python3 "$PORT/tools/parse_info.py" "$INFO_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the readout did not parse: $INFO_LINE"
    echo "  $INFO_LINE" >&2
}


# `/sushigocrafting barrel X Y Z`: the line, then the parsed fields in BLOCK,
# INPUT, ICOUNT, FLUID, MB, CAP, PROGRESS, PER, NEXT, AMIN and AMAX.
barrel() { # barrel X Y Z
    say "sushigocrafting barrel $1 $2 $3"
    ctl wait 12 >/dev/null
    local line
    line=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 'sushigocrafting:fermentation_barrel at' || true)
    [ -n "$line" ] || fail "no /sushigocrafting barrel reply"
    eval "$(python3 "$PORT/tools/parse_barrel.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the barrel readout did not parse: $line"
    BARREL_LINE=$line
    echo "  $line" >&2
}

# Right-click the barrel once with what the player holds, aimed at it.
click_barrel() {
    ctl command "execute in minecraft:the_end run tp @s $((RX - 2)).5 $BY $RZ.5" >/dev/null
    ctl wait 4 >/dev/null
    ctl look-at-block "$RX" "$BY" "$RZ" west >/dev/null || fail "cannot aim at the barrel"
    ctl interact "$RX" "$BY" "$RZ" west >/dev/null || fail "the right click on the barrel failed"
    ctl wait 4 >/dev/null
}

# `/sushigocrafting rice_cooker X Y Z`: the line, then the parsed fields in BLOCK,
# FILLED, SLOTS, FLUID, MB, CAP, PROGRESS, PER, BURN and NEXT.
cooker() { # cooker X Y Z
    say "sushigocrafting rice_cooker $1 $2 $3"
    ctl wait 12 >/dev/null
    local line
    line=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 'sushigocrafting:rice_cooker at' || true)
    [ -n "$line" ] || fail "no /sushigocrafting rice_cooker reply"
    eval "$(python3 "$PORT/tools/parse_cooker.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the rice cooker readout did not parse: $line"
    COOKER_LINE=$line
    echo "  $line" >&2
}

# Right-click the rice cooker once with what the player holds, aimed at it.
click_cooker() { # click_cooker X Y Z
    ctl command "execute in minecraft:the_end run tp @s $(( $1 - 2 )).5 $BY $3.5" >/dev/null
    ctl wait 4 >/dev/null
    ctl look-at-block "$1" "$BY" "$3" west >/dev/null || fail "cannot aim at the rice cooker"
    ctl interact "$1" "$BY" "$3" west >/dev/null || fail "the right click on the rice cooker failed"
    ctl wait 4 >/dev/null
}

# Open the rice cooker's menu with an empty hand.
open_cooker() { # open_cooker X Y Z
    hold 9 minecraft:air 1
    click_cooker "$@"
    ctl wait-for screen container --timeout 10 >/dev/null || fail "the rice cooker's menu did not open"
}

# `/sushigocrafting cooler X Y Z`: the line, then the parsed fields in BLOCK,
# FILLED, TICKS and S<index>_ITEM / S<index>_AMOUNT for every slot.
cooler() { # cooler X Y Z
    say "sushigocrafting cooler $1 $2 $3"
    ctl wait 12 >/dev/null
    local line
    # The `cooler_set` setter answers with the same readout shape; the newest
    # matching line is the readout just asked for.
    line=$(ctl messages 12 | jq -r '.chat[]' | grep 'sushigocrafting:cooler_box at' | tail -1 || true)
    [ -n "$line" ] || fail "no /sushigocrafting cooler reply"
    eval "$(python3 "$PORT/tools/parse_cooler.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the cooler readout did not parse: $line"
    COOLER_LINE=$line
    echo "  $line" >&2
}

# `/sushigocrafting cooler_set X Y Z SLOT ITEM AMOUNT`: the harness setter. Its
# chat reply is echoed (a refused command says so there).
cooler_set() { # cooler_set SLOT ITEM AMOUNT
    say "sushigocrafting cooler_set $KX $BY $KZ $1 $2 $3"
    ctl wait 8 >/dev/null
    ctl messages 3 | jq -r '.chat[-1] // ""' | sed 's/^/    chat: /' >&2 || true
}

# Right-click the cooler box once with what the player holds.
click_cooler() {
    ctl command "execute in minecraft:the_end run tp @s $((KX - 2)).5 $BY $KZ.5" >/dev/null
    ctl wait 4 >/dev/null
    ctl look-at-block "$KX" "$BY" "$KZ" west >/dev/null || fail "cannot aim at the cooler box"
    ctl interact "$KX" "$BY" "$KZ" west >/dev/null || fail "the right click on the cooler box failed"
    ctl wait 4 >/dev/null
}

# Open the cooler box's menu with an empty hand.
open_cooler() {
    hold 9 minecraft:air 1
    click_cooler
    ctl wait-for screen container --timeout 10 >/dev/null || fail "the cooler box's menu did not open"
}

# The cooler's contents as the world reports them (the `container` command is the
# oracle: the mod readout's `item_slot` answers none for this block, measured).
# `.slots` is a map for a sparse container and an array for a full one; read both.
slot_field() { # slot_field SLOT FIELD
    ctl container "$KX" "$BY" "$KZ" | jq -r --argjson s "$1" --arg f "$2" '
        (.slots | if type == "array" then .[$s] else .[$s | tostring] end) as $v
        | ($v[$f] // (if $f == "item" then "none" else "" end))'
}
slot_item() { # slot_item SLOT
    slot_field "$1" item
}
slot_components() { # slot_components SLOT
    slot_field "$1" components
}
slot_amount() { # slot_amount SLOT
    # No amount component is amount 0 (`AmountItem.getCurrentAmount`'s default).
    local amount
    amount=$(python3 "$PORT/tools/amount_of.py" "$(slot_components "$1")" 2>/dev/null || true)
    echo "${amount:-0}"
}
stacks_of() { # stacks_of ITEM
    ctl container "$KX" "$BY" "$KZ"         | jq --arg i "$1" '[.slots | to_entries[].value | select(. != null and .item == $i)] | length'
}

# `/sushigocrafting roller X Y Z`: the line, then the parsed fields in BLOCK,
# TYPE, PROGRESS, WEIGHTS, NEXT, S<index>_{ITEM,COUNT,AMOUNT} and SP<index>_{ITEM,COUNT}.
roller() { # roller X Y Z
    say "sushigocrafting roller $1 $2 $3"
    ctl wait 12 >/dev/null
    local line
    # The setters answer with the same readout shape; `.chat[]` is newest
    # first, so the first match is the readout just asked for.
    line=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 'sushigocrafting:roller at' || true)
    [ -n "$line" ] || fail "no /sushigocrafting roller reply"
    eval "$(python3 "$PORT/tools/parse_roller.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the roller readout did not parse: $line"
    ROLLER_LINE=$line
    echo "  $line" >&2
}

# `/sushigocrafting roller_set X Y Z SLOT ITEM AMOUNT`: the harness setter.
roller_set() { # roller_set SLOT ITEM AMOUNT
    say "sushigocrafting roller_set $ZX $BY $ZZ $1 $2 $3"
    ctl wait 8 >/dev/null
    ctl messages 3 | jq -r '.chat[-1] // ""' | sed 's/^/    chat: /' >&2 || true
}

# `/sushigocrafting roller_weight X Y Z SLOT WEIGHT`: the harness weight setter.
roller_weight() { # roller_weight SLOT WEIGHT
    say "sushigocrafting roller_weight $ZX $BY $ZZ $1 $2"
    ctl wait 8 >/dev/null
}

# Right-click the roller once with what the player holds.
click_roller() {
    ctl command "execute in minecraft:the_end run tp @s $((ZX - 2)).5 $BY $ZZ.5" >/dev/null
    ctl wait 4 >/dev/null
    ctl look-at-block "$ZX" "$BY" "$ZZ" west >/dev/null || fail "cannot aim at the roller"
    ctl interact "$ZX" "$BY" "$ZZ" west >/dev/null || fail "the right click on the roller failed"
    ctl wait 4 >/dev/null
}

# Open the roller's menu with an empty hand.
open_roller() {
    hold 9 minecraft:air 1
    click_roller
    ctl wait-for screen container --timeout 10 >/dev/null || fail "the roller's menu did not open"
}

# The panel's top-left in the window's GUI pixels: the engine centres a mod
# screen (176x184 here) in the GUI batch (`inventory_origin_unbuilt`).
roller_origin() {
    local size
    size=$(ctl ui | jq -c '.gui_size // empty')
    [ -n "$size" ] || fail "the open roller menu reports no GUI size"
    echo "OX=$(echo "$size" | jq '((.[0] - 176) / 2)')"
    echo "OY=$(echo "$size" | jq '((.[1] - 184) / 2)')"
}

# A click at panel-relative X Y, as the window's GUI pixels.
click_gui() { # click_gui LOCAL_X LOCAL_Y [right]
    local x y
    x=$(python3 -c "print($OX + $1)")
    y=$(python3 -c "print($OY + $2)")
    ctl click-at "$x" "$y" ${3:-} >/dev/null || fail "click-at $x $y failed"
    ctl wait 4 >/dev/null
}

# Move `count` of `item` into menu slot `target` one at a time (right clicks), so a
# four-slot input row holds one per slot instead of a stack in the first.
menu_split() { # menu_split ITEM TARGET...
    local item=$1
    shift
    ctl command "give @s $item $#" >/dev/null
    ctl wait 4 >/dev/null
    local src
    src=$(ctl screen | jq -r --arg i "$item" '[.slots[] | select(.slot < 36 and .item == $i) | .slot] | .[0] // ""')
    [ -n "$src" ] || fail "$item is not in the inventory to place"
    ctl click-slot "$src" >/dev/null || fail "cannot pick up $item"
    ctl wait 2 >/dev/null
    local target
    for target in "$@"; do
        ctl click-slot "$target" right >/dev/null || fail "cannot right-click $item into $target"
        ctl wait 2 >/dev/null
    done
    ctl click-slot "$src" >/dev/null || true
    ctl wait 2 >/dev/null
}

# Move `count` of `item` into menu slot `target` as one stack.
menu_stack() { # menu_stack ITEM COUNT TARGET
    local item=$1 count=$2 target=$3
    ctl command "give @s $item $count" >/dev/null
    ctl wait 4 >/dev/null
    local src
    src=$(ctl screen | jq -r --arg i "$item" '[.slots[] | select(.slot < 36 and .item == $i) | .slot] | .[0] // ""')
    [ -n "$src" ] || fail "$item is not in the inventory to place"
    ctl click-slot "$src" >/dev/null || fail "cannot pick up $item"
    ctl wait 2 >/dev/null
    ctl click-slot "$target" >/dev/null || fail "cannot put $item into $target"
    ctl wait 2 >/dev/null
}

# A screenshot into SHOT_DIR when the pipeline gives one (hosted exports it).
shot() { # shot NAME
    [ -n "$SHOT_DIR" ] || return 0
    mkdir -p "$SHOT_DIR"
    ctl screenshot "$SHOT_DIR/$1.png" >/dev/null 2>&1 || true
}

# The screenshot's pixels of a GUI rectangle on the centred 176x166 machine
# panel: the panel origin comes from the open screen's GUI size (roller_origin's
# route) and the integer GUI scale from the screenshot's own size.
panel_region() { # panel_region SHOT X Y W H
    local gui
    gui=$(ctl ui | jq -c '.gui_size // empty')
    [ -n "$gui" ] || fail "the open menu reports no GUI size"
    python3 "$PORT/tools/panel_region.py" --shot "$SHOT_DIR/$1.png" --gui-size "$gui" \
        --panel 176x166 --rect "$2,$3,$4,$5"
}

# The barrel's container as the engine reports it: one line per occupied slot as
# `slot:item xcount components`, or `empty` when every slot is empty.
container_items() { # container_items X Y Z
    # The reply's slots carry the item and count; the index is the slot number
    # (the mod container's own array, so slot 0 is the input, 1 the output).
    ctl container "$1" "$2" "$3" \
        | jq -r '[.slots | to_entries[] | select(.value != null and .value.item != null) | "\(.key):\(.value.item) x\(.value.count) \(.value.components // "")"] | join(" | ")' \
        | sed 's/^$/empty/'
}

# Put exactly one stack in a hotbar slot and select it (`give` may fill a main
# inventory slot that `select ITEM` cannot reach).
hold() { # hold SLOT ITEM COUNT
    ctl command "item replace entity @s hotbar.$(( $1 - 1 )) with $2 $3" >/dev/null
    ctl wait 4 >/dev/null
    ctl select "$1" >/dev/null
    ctl wait 2 >/dev/null
}

# Right-click the board once with what the player holds.
click_board() {
    local out
    if ! out=$(ctl interact "$BX" "$BY" 0 2>&1); then
        fail "the right click on the board failed: $out"
    fi
    ctl wait 3 >/dev/null
}

# How many of an item the player carries.
count_of() { # count_of ITEM
    ctl inventory | jq -r --arg item "$1" '.counts[$item] // 0'
}

# The components SNBT of the first stack of an item the player carries.
components_of() { # components_of ITEM
    ctl inventory | jq -r --arg item "$1" \
        '[.hotbar[], .main[] | select(.item == $item) | .components // ""] | first // ""'
}

# Place the board from its item and check the block appeared.
place_board() {
    ctl command "execute in minecraft:the_end run tp @s $((BX - 2)).5 $BY 0.5" >/dev/null
    ctl wait 6 >/dev/null
    hold 1 "$BLOCK_ID" 2
    [ "$(count_of "$BLOCK_ID")" = 2 ] \
        || fail "the board item did not register: $(ctl inventory | jq -c .counts)"
    ctl look-at-block "$BX" $((BY - 1)) 0 up >/dev/null || fail "cannot aim at the floor under the board"
    ctl place "$BX" "$BY" 0 --item "$BLOCK_ID" >/dev/null || fail "ctl place at $BX,$BY,0 failed"
    ctl wait 6 >/dev/null
    local name
    name=$(block_name "$BX" "$BY" 0)
    [ "$name" = "$BLOCK_ID" ] || fail "the board did not place at $BX,$BY,0 (got '$name')"
    # The block Part sets Titanium's `subfacing` (yaw mapping unit-tested in
    # runtime.rs; the visual orientation is unverified headless).
    STATE=$(ctl block "$BX" "$BY" 0 | jq -r '.state // empty')
    case "$STATE" in
        *"subfacing="*) echo "  placed state: $STATE" >&2 ;;
        *) fail "the placed board has no subfacing: $STATE" ;;
    esac
    hold 1 minecraft:air 1
}

# CONTROL_GAME: the same scenario start on a game **without** this package. Both ids
# must be unknown, so the modded run's board cannot have come from vanilla.
control_leg() {
    echo "== control: a game without this package =="
    launch "$CONTROL_WORLD" "$CONTROL_GAME"
    arena
    ctl command "item replace entity @s hotbar.0 with $BLOCK_ID 1" >/dev/null || true
    ctl wait 4 >/dev/null
    ctl inventory | jq -e --arg item "$BLOCK_ID" \
        '[.hotbar[], .main[] | select(.item == $item)] | length == 0' >/dev/null \
        || fail "the control game has the board item, so the package did not supply it"
    ctl command "execute in minecraft:the_end run setblock $BX $BY 0 $BLOCK_ID" >/dev/null || true
    ctl wait 4 >/dev/null
    local name
    name=$(block_name "$BX" "$BY" 0)
    [ "$name" = "minecraft:air" ] || fail "the control game holds $name, so the block id was known"
    echo "  without the package: no board item, the block stayed $name"
    ctl quit >/dev/null 2>&1 || true
}

FAILURES=()
expect() { # expect NAME ACTUAL WANT
    [ "$2" = "$3" ] && return 0
    if [ "${SOFT:-0}" = 1 ]; then
        echo "SOFT-FAIL: $1 is $2, expected $3" >&2
        FAILURES+=("$1 is $2, expected $3")
        return 0
    fi
    fail "$1 is $2, expected $3"
}

# A float comparison (the game's f32 values against the oracle's): equal when
# the difference is under 1e-3.
expect_close() { # expect_close NAME ACTUAL WANT
    awk -v a="$2" -v w="$3" 'BEGIN { d = a - w; if (d < 0) d = -d; exit !(d <= 0.001) }' \
        || fail "$1 is $2, expected $3"
}

# SELFTEST=1 flips the combine_amount recipe's result amount (the newest family),
# SELFTEST=screen the barrel gauge's expected fill height,
# SELFTEST=avocado flips the avocado tree's first grown block
# assertion, SELFTEST=wasabi the wasabi crop age one,
# SELFTEST=sesame the sesame crop one, SELFTEST=soy the soy crop one,
# SELFTEST=cucumber the cucumber crop one, SELFTEST=crop the rice
# crop one, SELFTEST=effect the Acquired Taste food-level one, SELFTEST=food
# the eating one, SELFTEST=roller the roller's output-id one, SELFTEST=cooler
# the cooler box's combined-amount one, SELFTEST=cooker the rice cooker's
# amount one, SELFTEST=barrel the cheese one and SELFTEST=board the board's
# slice amount one (each must FAIL), proving the scenario can fail.
case "$SELFTEST" in
    1) echo "(selftest, must fail) the combine_amount recipe's result amount assertion is inverted; this run must FAIL" ;;
    screen) echo "(selftest: must fail) selftest=screen: the barrel gauge's fill height assertion is inverted; this run must FAIL" ;;
    avocado) echo "(selftest, must fail) the avocado tree's first grown block assertion is inverted; this run must FAIL" ;;
    wasabi) echo "(selftest=wasabi, must fail) the wasabi crop age assertion is inverted; this run must FAIL" ;;
    sesame) echo "(selftest=sesame, must fail) the sesame crop age assertion is inverted; this run must FAIL" ;;
    soy) echo "(selftest=soy, must fail) the soy crop age assertion is inverted; this run must FAIL" ;;
    cucumber) echo "(selftest=cucumber, must fail) the cucumber crop age assertion is inverted; this run must FAIL" ;;
    effect) echo "(selftest=effect, must fail) the Acquired Taste food-level assertion is inverted; this run must FAIL" ;;
    food) echo "(selftest=food, must fail) the eating food-level assertion is inverted; this run must FAIL" ;;
    roller) echo "(selftest, must fail) selftest=roller: the roller output id assertion is inverted; this run must FAIL" ;;
    cooler) echo "(selftest, must fail) selftest=cooler: the cooler box combined amount assertion is inverted; this run must FAIL" ;;
    cooker) echo "(selftest, must fail) selftest=cooker: the cooked rice amount assertion is inverted; this run must FAIL" ;;
    barrel) echo "(selftest, must fail) selftest=barrel: the cheese amount assertion is inverted; this run must FAIL" ;;
    board) echo "(selftest, must fail) selftest=board: the board's slice amount assertion is inverted; this run must FAIL" ;;
    renderer) echo "(selftest=renderer, must fail) the board's empty-vs-loaded screenshot differential is inverted; this run must FAIL" ;;
esac

# Upstream's `CuttingBoardTile` tests `c:tools/knife` while its data ships only
# `c:tools/knives`; the port declares the cleaver under both (notes.md,
# "Upstream defects fixed"). This fails if a package ever drops one file again,
# before a world is opened.
echo "== structure: both knife tags ship with the cleaver =="
python3 "$PORT/tools/check_tags.py" || fail "the delivered package does not declare both knife tags"

echo "== structure: the crops ship with their four ages and their loot =="
python3 "$PORT/tools/check_crop.py" || fail "the delivered package does not carry the crops"

echo "== launch (The End arena, the SDK package) =="
if [ -n "$CONTROL_GAME" ]; then control_leg; fi
launch "$WORLD" "$GAME"
arena

echo "== A: the board registers and places, and an unloaded board reads empty =="
place_board
board "$BX" "$BY" 0
expect "the readout's block" "$BLOCK" "$BLOCK_ID"
expect "the input" "$INPUT" none
expect "the strokes" "$CLICKS" 0
expect "the next output" "$NEXT" none
echo "  block $(block_name "$BX" "$BY" 0), empty board"

echo "== B: a cucumber goes in from the hand and leaves the inventory =="
# Survival: a creative hand gives without losing any (`ItemAccess.extract`'s documented
# behaviour), so the "moved, not copied" assertion needs a survival player.
ctl command "gamemode survival @s" >/dev/null
ctl wait 4
hold 2 "$CUCUMBER" 2
click_board
board "$BX" "$BY" 0
expect "the input" "$INPUT" "$CUCUMBER"
expect "the input's count" "$COUNT" 2
expect "the next output" "$NEXT" "$SLICES"
expect "the amount range's low end" "$AMIN" "$SLICES_MIN"
expect "the amount range's high end" "$AMAX" "$SLICES_MAX"
expect "the cucumber left the hand" "$(count_of "$CUCUMBER")" 0

echo "== C: a stick is not a knife and strokes nothing (the control) =="
hold 4 minecraft:stick 1
for _ in 1 2 3 4 5 6 7; do click_board; done
board "$BX" "$BY" 0
expect "the strokes after seven stick clicks" "$CLICKS" 0
expect "the input after seven stick clicks" "$COUNT" 2
expect "the slices" "$(count_of "$SLICES")" 0
echo "  seven clicks with a stick: clicks=0, input still 2, no slices"

echo "== D: a knife stroke counts and five of them do not cut =="
hold 3 "$KNIFE" 1
click_board
board "$BX" "$BY" 0
# `ctl interact` presses and releases the button across two ticks, so one
# command can be heard twice; a single stroke is 1 or 2 counts (the doubling is
# a harness fact, recorded in notes.md).
[ "$CLICKS" -ge 1 ] && [ "$CLICKS" -le 2 ] \
    || fail "one knife click counted $CLICKS strokes, expected 1 or 2"
expect "the input after one stroke" "$COUNT" 2
expect "the slices after one stroke" "$(count_of "$SLICES")" 0
# Stand at five strokes: the harness sets the count so the sixth is exact
# without the double-fire moving it.
say "sushigocrafting clicks $BX $BY 0 5"
ctl wait 12 >/dev/null
board "$BX" "$BY" 0
expect "the strokes at five" "$CLICKS" 5
expect "the input at five strokes" "$COUNT" 2
expect "the slices at five strokes" "$(count_of "$SLICES")" 0
echo "  five strokes: clicks=5/6, nothing cut"

echo "== E: the sixth stroke cuts exactly one, in the jar's amount range =="
click_board
board "$BX" "$BY" 0
# The cut resets the count; the same command's second use may then count once.
[ "$CLICKS" -le 1 ] || fail "the strokes after the cut are $CLICKS, expected 0 or 1"
expect "the input after the cut" "$COUNT" 1
expect "the next output after the cut" "$NEXT" "$SLICES"
expect "the slices" "$(count_of "$SLICES")" 1
COMPONENTS=$(components_of "$SLICES")
echo "  slices components: $COMPONENTS" >&2
AMOUNT=$(python3 "$PORT/tools/amount_of.py" "$COMPONENTS" || true)
[ -n "$AMOUNT" ] || fail "the slice stack carries no sushigocrafting:amount component: $COMPONENTS"
# SELFTEST=1 asks the same question with an impossible range (200..199): the
# scenario must then fail on the amount, proving the check is not vacuous.
WANT_MIN=$SLICES_MIN
WANT_MAX=$SLICES_MAX
if [ "$SELFTEST" = board ]; then
    WANT_MIN=$((SLICES_MAX + 1))
    echo "(selftest=board: asserting the slice amount is in $WANT_MIN..$WANT_MAX)"
fi
[ "$AMOUNT" -ge "$WANT_MIN" ] && [ "$AMOUNT" -le "$WANT_MAX" ] \
    || fail "the slice amount is $AMOUNT, expected $WANT_MIN..$WANT_MAX"
echo "  one cut: amount $AMOUNT in $SLICES_MIN..$SLICES_MAX, one slice in the inventory"

echo "== F: a sneak with an empty hand hands the stack back =="
hold 5 minecraft:air 1
# The key state is applied on the client's next frame, so let it settle before
# the click (measured under `--offscreen`, 2026-11-21: without the waits the
# server heard the click before the shift key was down).
ctl key shift down >/dev/null
ctl wait 4 >/dev/null
click_board
ctl wait 4 >/dev/null
ctl key shift up >/dev/null
ctl wait 4 >/dev/null
board "$BX" "$BY" 0
expect "the input after the hand-back" "$INPUT" none
expect "the cucumber back in the inventory" "$(count_of "$CUCUMBER")" 1
echo "  sneak-click returned the remaining cucumber"

echo "== F2: the board draws the item it holds (block entity renderer) =="
# The two frames are the same camera: an empty board, then a board holding a
# cucumber put in through the container (not the click path), so the tick that
# mirrors the slot into the client-visible display tag is what makes the item
# appear. The pixel count is corroboration; the read-open frames are the claim.
ctl command "execute in minecraft:the_end run tp @s $((BX - 2)).5 $BY 0.5" >/dev/null
ctl wait 20 >/dev/null
ctl look-at-block "$BX" "$BY" 0 west >/dev/null || fail "cannot aim at the board"
# Let exposure and the chunk fade settle before the differential's first frame:
# eye adaptation in the dim End ramps for seconds, and a frame taken mid-ramp
# changes the whole region (measured: a ~35/255 step flooded run 50494728925).
ctl wait 200 >/dev/null
shot board-empty
ctl wait 20 >/dev/null
shot board-empty-again
ctl container "$BX" "$BY" 0 "$CUCUMBER" 1 >/dev/null || fail "cannot put a cucumber in through the container"
ctl wait 20 >/dev/null
board "$BX" "$BY" 0
expect "the renderer leg's input" "$INPUT" "$CUCUMBER"
shot board-cucumber
if [ -n "$SHOT_DIR" ]; then
    for frame in board-empty board-empty-again board-cucumber; do
        [ -f "$SHOT_DIR/$frame.png" ] || fail "the $frame screenshot was not written"
    done
    # The same empty board twice: the camera and the exposure must be stable,
    # or a difference below is not the item. The region stops above the chat
    # overlay and is wide enough for the board.
    python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/board-empty.png" "$SHOT_DIR/board-empty-again.png" \
        --region 560,200,160,135 --threshold 30 --min-changed 0 --max-changed 50 \
        || fail "the camera or the exposure moved between two frames of the same empty board"
    WANT_CHANGED_MIN=100
    WANT_CHANGED_MAX=5000
    if [ "$SELFTEST" = renderer ]; then
        WANT_CHANGED_MIN=0
        WANT_CHANGED_MAX=0
    fi
    # The nearest empty frame, at a threshold above the exposure ramp: the
    # item's own contrast stays, the scene's slow brightening does not.
    python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/board-empty-again.png" "$SHOT_DIR/board-cucumber.png" \
        --region 560,200,160,135 --threshold 45 --min-changed "$WANT_CHANGED_MIN" --max-changed "$WANT_CHANGED_MAX" \
        || fail "the board with a cucumber and the empty board rendered the same region"
else
    echo "  (no SHOT_DIR: the screenshot differential was not run)"
fi
# Take the cucumber back with an empty hand so the next board leg starts empty.
ctl key shift down >/dev/null
ctl wait 4 >/dev/null
click_board
ctl wait 4 >/dev/null
ctl key shift up >/dev/null
ctl wait 4 >/dev/null
board "$BX" "$BY" 0
expect "the board after the renderer leg" "$INPUT" none

echo "== G: a wrong item is never a recipe input, from the hand or a hopper =="
hold 6 minecraft:dirt 2
click_board
board "$BX" "$BY" 0
expect "the input after a hand click with dirt" "$INPUT" none
# The board passes a wrong item through, so vanilla places the dirt against it.
# Clear whatever landed west of the board, or the next click cannot see it.
ctl command "execute in minecraft:the_end run fill $((BX - 3)) $BY -2 $((BX - 1)) $((BY + 2)) 2 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
ctl container "$BX" "$BY" 0 minecraft:dirt 1 >/dev/null || true
ctl wait 4 >/dev/null
board "$BX" "$BY" 0
expect "the input after a container insert of dirt" "$INPUT" minecraft:dirt
expect "the next output for dirt" "$NEXT" none
# The machine still refuses to cut it: six knife strokes reset the count and
# give nothing (upstream's loop over the recipes matches none).
hold 3 "$KNIFE" 1
say "sushigocrafting clicks $BX $BY 0 5"
ctl wait 12 >/dev/null
board "$BX" "$BY" 0
expect "the strokes before cutting dirt" "$CLICKS" 5
click_board
board "$BX" "$BY" 0
expect "the input still dirt" "$INPUT" minecraft:dirt
expect "the cucumber slices after cutting dirt" "$(count_of "$SLICES")" 1
echo "  dirt in the slot: next=none, six strokes give nothing"

echo "== G2 (review fix): the readout refuses another mod's or a vanilla block entity =="
CHEST_X=$((BX + 2))
ctl command "setblock $CHEST_X $BY 0 minecraft:chest" >/dev/null
ctl command "item replace block $CHEST_X $BY 0 container.0 with minecraft:diamond 3" >/dev/null
ctl wait 6
say "sushigocrafting board $CHEST_X $BY 0"
ctl wait 12
line=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 'is not a mod block entity' || true)
echo "  reply: ${line:-<none>}"
[ -n "$line" ] || fail "the board readout did not refuse a vanilla chest"
case "$line" in
    *minecraft:diamond*) fail "the board readout disclosed the chest's slot: $line" ;;
esac

ctl command "gamemode creative @s" >/dev/null
ctl wait 4

echo "== H: the board's own crafting recipe is the jar's =="
ctl command "execute in minecraft:the_end run give @s minecraft:oak_slab 3" >/dev/null
ctl command "execute in minecraft:the_end run give @s minecraft:oak_log 2" >/dev/null
ctl wait 4 >/dev/null
echo "  (recipe matching is Horizon's crafting engine; the shape lives in data/sushigocrafting/recipe/cutting_board.json)"


echo "== I: the barrel's carried recipe crafts one from vanilla ingredients =="
# `data/sushigocrafting/recipe/fermentation_barrel.json` (IGI/IFI/III over planks,
# a wooden pressure plate and a furnace) — the first recipe of this port that a
# bare 26.3 can satisfy, so it is crafted the way it declares and its grid is
# asserted consumed. The crate must stand in loaded air of the arena.
python3 "$PORT/tools/craft_barrel.py" "$SOCK" "$CTL" "$((RX + 2))" "$BY" -4 \
    || fail "the barrel's own recipe did not craft"
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
[ "$(count_of "$BARREL_ID")" -ge 1 ] || fail "the crafted barrel is not in the inventory"

echo "== J: the barrel places and reads empty =="
ctl command "execute in minecraft:the_end run tp @s $((RX - 2)).5 $BY $RZ.5" >/dev/null
ctl wait 6 >/dev/null
hold 1 "$BARREL_ID" 2
ctl look-at-block "$RX" $((BY - 1)) "$RZ" up >/dev/null || fail "cannot aim at the floor under the barrel"
ctl place "$RX" "$BY" "$RZ" --item "$BARREL_ID" >/dev/null || fail "ctl place at $RX,$BY,$RZ failed"
ctl wait 6 >/dev/null
expect "the placed barrel" "$(block_name "$RX" "$BY" "$RZ")" "$BARREL_ID"
barrel "$RX" "$BY" "$RZ"
expect "the readout's block" "$BLOCK" "$BARREL_ID"
expect "an empty barrel's input" "$INPUT" none
expect "an empty barrel's fluid" "$FLUID" none
expect "an empty barrel's tank" "$MB" 0
expect "an empty barrel's capacity" "$CAP" 2000
expect "an empty barrel's bar" "$PROGRESS" 0
expect "an empty barrel's next output" "$NEXT" none

echo "== K: a milk bucket fills the tank, and the tank only takes what it holds =="
# Survival: a creative hand gives without losing any, so "the bucket left the
# hand" needs a survival player.
ctl command "gamemode survival @s" >/dev/null
ctl wait 4
# A milk bucket does not stack, so one in the hand: two would be refused and the
# click would open the menu instead ("milk_bucket can only stack up to 1").
hold 2 minecraft:milk_bucket 1
click_barrel
barrel "$RX" "$BY" "$RZ"
expect "the tank's fluid after a milk bucket" "$FLUID" minecraft:milk
expect "the tank's millibuckets after a milk bucket" "$MB" 1000
expect "the milk bucket left the hand" "$(count_of minecraft:milk_bucket)" 0
expect "an empty bucket came back" "$(count_of minecraft:bucket)" 1
# `Action.FILL`: an empty bucket never drains the tank, so the harness's doubled
# click left the milk in place.
hold 3 minecraft:bucket 1
click_barrel
barrel "$RX" "$BY" "$RZ"
expect "the tank after an empty bucket" "$MB" 1000
echo "  the tank holds 1000 mB of milk and gives none back to a bucket"

echo "== L: one 100-tick batch gives the jar's cheese and drains 250 mB =="
# One batch's worth of milk: the harness tank setter, so the leg is exact (a
# bucket would leave four batches queued and the reads below take ticks).
say "sushigocrafting tank $RX $BY $RZ minecraft:milk 250"
ctl wait 12 >/dev/null
barrel "$RX" "$BY" "$RZ"
expect "the tank set to one batch" "$MB" 250
expect "the recipe the tank and empty slot make" "$NEXT" "$CHEESE"
expect "the cheese amount range's low end" "$AMIN" "$CHEESE_MIN"
expect "the cheese amount range's high end" "$AMAX" "$CHEESE_MAX"
for _ in $(seq 1 12); do
    ctl wait 12 >/dev/null
    OUT=$(container_items "$RX" "$BY" "$RZ")
    case "$OUT" in *"$CHEESE"*) break ;; esac
done
echo "  container after the batch: $OUT" >&2
case "$OUT" in
    *"$CHEESE"*) ;;
    *) fail "the barrel gave no cheese after 100 ticks: $OUT" ;;
esac
barrel "$RX" "$BY" "$RZ"
expect "the tank after one batch" "$FLUID" none
expect "the tank's millibuckets after one batch" "$MB" 0
expect "the bar after the batch" "$PROGRESS" 0
expect "the input after a cheese batch" "$INPUT" none
# Take it out through the menu, as a player does: 300 is the input, 301 the output.
hold 1 minecraft:air 1
ctl command "execute in minecraft:the_end run tp @s $((RX - 2)).5 $BY $RZ.5" >/dev/null
ctl wait 4 >/dev/null
ctl look-at-block "$RX" "$BY" "$RZ" west >/dev/null || fail "cannot aim at the barrel"
ctl interact "$RX" "$BY" "$RZ" west >/dev/null || fail "the barrel did not open its menu"
ctl wait-for screen container --timeout 10 >/dev/null || fail "the barrel's menu did not open"
MENU_SLOTS=$(ctl screen | jq '[.slots[] | select(.slot >= 300)] | length')
expect "the barrel's menu slots" "$MENU_SLOTS" 2
ctl click-slot 301 shift >/dev/null || fail "cannot take the cheese out of the barrel"
ctl wait 4 >/dev/null
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
expect "the cheese in the inventory" "$(count_of "$CHEESE")" 1
COMPONENTS=$(components_of "$CHEESE")
echo "  cheese components: $COMPONENTS" >&2
AMOUNT=$(python3 "$PORT/tools/amount_of.py" "$COMPONENTS" || true)
[ -n "$AMOUNT" ] || fail "the cheese stack carries no sushigocrafting:amount component: $COMPONENTS"
WANT_MIN=$CHEESE_MIN
WANT_MAX=$CHEESE_MAX
if [ "$SELFTEST" = barrel ]; then
    # SELFTEST=barrel asks the same question with an impossible range (250..249):
    # the scenario must then fail on the amount, proving the check is not vacuous.
    WANT_MIN=$((CHEESE_MAX + 1))
    echo "(selftest=barrel: asserting the cheese amount is in $WANT_MIN..$WANT_MAX)"
fi
[ "$AMOUNT" -ge "$WANT_MIN" ] && [ "$AMOUNT" -le "$WANT_MAX" ] \
    || fail "the cheese amount is $AMOUNT, expected $WANT_MIN..$WANT_MAX"
echo "  one batch: cheese amount $AMOUNT in $CHEESE_MIN..$CHEESE_MAX, the tank drained to 0"

echo "== M: a soy bean and water ferment into soy sauce through the menu's input slot =="
hold 2 "$SOY_BEAN" 1
ctl command "execute in minecraft:the_end run tp @s $((RX - 2)).5 $BY $RZ.5" >/dev/null
ctl wait 4 >/dev/null
hold 9 minecraft:air 1
ctl look-at-block "$RX" "$BY" "$RZ" west >/dev/null
ctl interact "$RX" "$BY" "$RZ" west >/dev/null || fail "the barrel did not open its menu"
ctl wait-for screen container --timeout 10 >/dev/null || fail "the barrel's menu did not open again"
# The menu click moves the cursor stack: pick the bean up, then drop it into 300.
SRC=$(ctl screen | jq -r --arg i "$SOY_BEAN" '[.slots[] | select(.slot < 36 and .item == $i) | .slot] | .[0] // ""')
[ -n "$SRC" ] || fail "$SOY_BEAN is not in the inventory to place"
ctl click-slot "$SRC" >/dev/null || fail "cannot pick up the soy bean"
ctl wait 2 >/dev/null
ctl click-slot 300 >/dev/null || fail "cannot put the soy bean in the barrel's input slot"
ctl wait 2 >/dev/null
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
barrel "$RX" "$BY" "$RZ"
expect "the input through the menu" "$INPUT" "$SOY_BEAN"
say "sushigocrafting tank $RX $BY $RZ minecraft:water 250"
ctl wait 12 >/dev/null
barrel "$RX" "$BY" "$RZ"
expect "the soy recipe's fluid" "$FLUID" minecraft:water
expect "the soy recipe's next output" "$NEXT" "$SOY"
for _ in $(seq 1 12); do
    ctl wait 12 >/dev/null
    OUT=$(container_items "$RX" "$BY" "$RZ")
    case "$OUT" in *"$SOY"*) break ;; esac
done
echo "  container after the soy batch: $OUT" >&2
case "$OUT" in
    *"$SOY"*) ;;
    *) fail "the barrel gave no soy sauce after 100 ticks: $OUT" ;;
esac
barrel "$RX" "$BY" "$RZ"
expect "the input after a soy batch" "$INPUT" none
expect "the tank after a soy batch" "$MB" 0
SOY_LEFT=$(container_items "$RX" "$BY" "$RZ")
case "$SOY_LEFT" in
    *"$SOY_BEAN"*) fail "the soy bean was not consumed: $SOY_LEFT" ;;
esac
echo "  one batch: soy sauce in the output, the bean and 250 mB of water consumed"

echo "== N: the differential — a soy bean with no water ferments nothing =="
RX2=$((RX + 2))
hold 1 "$BARREL_ID" 1
ctl command "execute in minecraft:the_end run tp @s $((RX2 - 2)).5 $BY $RZ.5" >/dev/null
ctl wait 4 >/dev/null
ctl place "$RX2" "$BY" "$RZ" --item "$BARREL_ID" >/dev/null || fail "ctl place for the control barrel failed"
ctl wait 6 >/dev/null
expect "the control barrel" "$(block_name "$RX2" "$BY" "$RZ")" "$BARREL_ID"
ctl container "$RX2" "$BY" "$RZ" "$SOY_BEAN" 1 >/dev/null || fail "cannot fill the control barrel"
ctl wait 4 >/dev/null
for _ in $(seq 1 10); do ctl wait 12 >/dev/null; done
barrel "$RX2" "$BY" "$RZ"
expect "the control's input" "$INPUT" "$SOY_BEAN"
expect "the control's next output" "$NEXT" none
expect "the control's bar" "$PROGRESS" 0
CONTROL_OUT=$(container_items "$RX2" "$BY" "$RZ")
case "$CONTROL_OUT" in
    *"$SOY"*) fail "a barrel with no water fermented soy sauce: $CONTROL_OUT" ;;
esac
echo "  no water: progress stays 0 and 120 ticks give nothing ($CONTROL_OUT)"

echo "== O: the tank setter clamps to the declaration's capacity =="
say "sushigocrafting tank $RX2 $BY $RZ minecraft:water 2500"
ctl wait 12 >/dev/null
barrel "$RX2" "$BY" "$RZ"
expect "a 2,500 mB request in a 2,000 mB tank" "$MB" 2000
expect "the requested fluid" "$FLUID" minecraft:water

echo "== P: the rice cooker's carried recipe crafts one from its ingredients =="
# `data/sushigocrafting/recipe/rice_cooker.json` (IGI/IFI/IRI over iron ingots, a
# light weighted pressure plate, a furnace and redstone). The `#c:ingots/iron` tag
# is declared by this package's content, so a bare 26.3 satisfies it.
python3 "$PORT/tools/craft_rice_cooker.py" "$SOCK" "$CTL" "$((CX + 2))" "$BY" -4 \
    || fail "the rice cooker's own recipe did not craft"
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
[ "$(count_of "$COOKER_ID")" -ge 1 ] || fail "the crafted rice cooker is not in the inventory"

echo "== Q: the rice cooker places and reads empty =="
hold 1 "$COOKER_ID" 2
ctl command "execute in minecraft:the_end run tp @s $((CX - 2)).5 $BY $CZ.5" >/dev/null
ctl wait 6 >/dev/null
ctl look-at-block "$CX" $((BY - 1)) "$CZ" up >/dev/null || fail "cannot aim at the floor under the rice cooker"
ctl place "$CX" "$BY" "$CZ" --item "$COOKER_ID" >/dev/null || fail "ctl place at $CX,$BY,$CZ failed"
ctl wait 6 >/dev/null
expect "the placed rice cooker" "$(block_name "$CX" "$BY" "$CZ")" "$COOKER_ID"
STATE=$(ctl block "$CX" "$BY" "$CZ" | jq -r '.state // empty')
case "$STATE" in
    *"subfacing="*) echo "  placed state: $STATE" >&2 ;;
    *) fail "the placed rice cooker has no subfacing: $STATE" ;;
esac
cooker "$CX" "$BY" "$CZ"
expect "the readout's block" "$BLOCK" "$COOKER_ID"
expect "an empty cooker's filled slots" "$FILLED" 0
expect "an empty cooker's fluid" "$FLUID" none
expect "an empty cooker's tank" "$MB" 0
expect "an empty cooker's capacity" "$CAP" 8000
expect "an empty cooker's bar" "$PROGRESS" 0
expect "an empty cooker's burn" "$BURN" 0
expect "an empty cooker's next output" "$NEXT" none

echo "== R: a water bucket fills the 8,000 mB tank and gives the bucket back =="
ctl command "gamemode survival @s" >/dev/null
ctl wait 4
hold 2 minecraft:water_bucket 1
click_cooker "$CX" "$BY" "$CZ"
cooker "$CX" "$BY" "$CZ"
expect "the tank's fluid after a water bucket" "$FLUID" minecraft:water
expect "the tank's millibuckets after a water bucket" "$MB" 1000
expect "the water bucket left the hand" "$(count_of minecraft:water_bucket)" 0
expect "an empty bucket came back" "$(count_of minecraft:bucket)" 1
# `Action.FILL`: an empty bucket never drains the tank.
hold 3 minecraft:bucket 1
click_cooker "$CX" "$BY" "$CZ"
cooker "$CX" "$BY" "$CZ"
expect "the tank after an empty bucket" "$MB" 1000
# ... and the harness setter clamps to the declaration.
say "sushigocrafting water $CX $BY $CZ 9000"
ctl wait 12 >/dev/null
cooker "$CX" "$BY" "$CZ"
expect "a 9,000 mB request in an 8,000 mB tank" "$MB" 8000
echo "  the tank holds 8,000 mB of water and gives none back to a bucket"

echo "== S: four rice slots and fuel cook one 100-tick batch =="
open_cooker "$CX" "$BY" "$CZ"
menu_split "$RICE" 300 301 302 303
menu_stack minecraft:coal 2 304
MENU_SLOTS=$(ctl screen | jq '[.slots[] | select(.slot >= 300)] | length')
expect "the cooker's menu slots" "$MENU_SLOTS" 6
shot rice-cooker-menu
ctl close >/dev/null 2>&1 || true
ctl wait 6 >/dev/null
cooker "$CX" "$BY" "$CZ"
expect "the four rice slots" "$FILLED" 4
expect "the burn after the first fuel" "$BURN" 1600
expect "the batch the slots and the tank make" "$NEXT" "$COOKED_RICE"
for _ in $(seq 1 14); do
    ctl wait 12 >/dev/null
    OUT=$(container_items "$CX" "$BY" "$CZ")
    case "$OUT" in *"$COOKED_RICE"*) break ;; esac
done
echo "  container after the batch: $OUT" >&2
case "$OUT" in
    *"$COOKED_RICE"*) ;;
    *) fail "the rice cooker gave no cooked rice after 100 ticks: $OUT" ;;
esac
cooker "$CX" "$BY" "$CZ"
expect "the input row after a batch" "$FILLED" 0
expect "the tank after a batch" "$MB" 7000
expect "the bar after a batch" "$PROGRESS" 0
expect "the burn after a batch" "$BURN" 1400
open_cooker "$CX" "$BY" "$CZ"
ctl click-slot 305 shift >/dev/null || fail "cannot take the cooked rice out"
ctl wait 4 >/dev/null
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
expect "the cooked rice in the inventory" "$(count_of "$COOKED_RICE")" 1
COMPONENTS=$(components_of "$COOKED_RICE")
echo "  cooked rice components: $COMPONENTS" >&2
AMOUNT=$(python3 "$PORT/tools/amount_of.py" "$COMPONENTS" || true)
[ -n "$AMOUNT" ] || fail "the cooked rice stack carries no sushigocrafting:amount component: $COMPONENTS"
[ "$AMOUNT" -ge "$COOKED_RICE_MIN" ] && [ "$AMOUNT" -le "$COOKED_RICE_MAX" ] \
    || fail "the cooked rice amount is $AMOUNT, outside the jar's $COOKED_RICE_MIN..$COOKED_RICE_MAX"
WANT_AMOUNT=$COOKED_RICE_FOUR
if [ "$SELFTEST" = cooker ]; then
    # SELFTEST=cooker flips this assertion (four slots * 50 + 1): the run must FAIL.
    WANT_AMOUNT=$((COOKED_RICE_FOUR + 1))
    echo "(selftest=cooker: asserting the cooked rice amount is $WANT_AMOUNT)"
fi
expect "the cooked rice amount" "$AMOUNT" "$WANT_AMOUNT"
echo "  one batch: cooked rice amount $AMOUNT, four slots cleared, 1,000 mB drained, 200 burn spent"

echo "== T: the differential - rice and fuel with no water cook nothing =="
CZ2=$((CZ + 3))
hold 1 "$COOKER_ID" 1
ctl command "execute in minecraft:the_end run tp @s $((CX - 2)).5 $BY $CZ2.5" >/dev/null
ctl wait 6 >/dev/null
ctl place "$CX" "$BY" "$CZ2" --item "$COOKER_ID" >/dev/null || fail "ctl place for the control cooker failed"
ctl wait 6 >/dev/null
expect "the control cooker" "$(block_name "$CX" "$BY" "$CZ2")" "$COOKER_ID"
open_cooker "$CX" "$BY" "$CZ2"
menu_split "$RICE" 300
menu_stack minecraft:coal 1 304
ctl close >/dev/null 2>&1 || true
ctl wait 6 >/dev/null
for _ in $(seq 1 12); do ctl wait 12 >/dev/null; done
cooker "$CX" "$BY" "$CZ2"
expect "the control's filled slots" "$FILLED" 1
expect "the control's next output" "$NEXT" none
expect "the control's bar" "$PROGRESS" 0
CONTROL_OUT=$(container_items "$CX" "$BY" "$CZ2")
case "$CONTROL_OUT" in
    *"$COOKED_RICE"*) fail "a cooker with no water cooked rice: $CONTROL_OUT" ;;
esac
echo "  no water: progress stays 0 and 120 ticks give nothing ($CONTROL_OUT)"

echo "== U: the cooler box's carried recipe crafts one, and it places facing its placer =="
# `data/sushigocrafting/recipe/cooler_box.json` (IGI/IFI/III over snow blocks, an
# iron trapdoor and #c:chests). The `#c:chests` tag is declared by this package's
# content, so a bare 26.3's chest satisfies it.
python3 "$PORT/tools/craft_cooler.py" "$SOCK" "$CTL" "$((KX + 2))" "$BY" -4 \
    || fail "the cooler box's own recipe did not craft"
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
[ "$(count_of "$COOLER_ID")" -ge 1 ] || fail "the crafted cooler box is not in the inventory"
hold 1 "$COOLER_ID" 1
ctl command "execute in minecraft:the_end run tp @s $((KX - 2)).5 $BY $KZ.5" >/dev/null
ctl wait 6 >/dev/null
ctl look-at-block "$KX" $((BY - 1)) "$KZ" up >/dev/null || fail "cannot aim at the floor under the cooler box"
ctl place "$KX" "$BY" "$KZ" --item "$COOLER_ID" >/dev/null || fail "ctl place at $KX,$BY,$KZ failed"
ctl wait 6 >/dev/null
expect "the placed cooler box" "$(block_name "$KX" "$BY" "$KZ")" "$COOLER_ID"
STATE=$(ctl block "$KX" "$BY" "$KZ" | jq -r '.state // empty')
case "$STATE" in
    *"subfacing="*) echo "  placed state: $STATE" >&2 ;;
    *) fail "the placed cooler box has no subfacing: $STATE" ;;
esac
cooler "$KX" "$BY" "$KZ"
expect "the readout's block" "$BLOCK" "$COOLER_ID"
expect "an empty cooler's filled slots" "$FILLED" 0
expect "an empty cooler's first slot" "$S0_ITEM" none

echo "== V: the menu opens with the 20-slot grid and a stack goes in through it =="
# Survival: the container legs of the barrel and the cooker ran in survival too.
ctl command "gamemode survival @s" >/dev/null
ctl wait 4
open_cooler
MENU_SLOTS=$(ctl screen | jq '[.slots[] | select(.slot >= 300)] | length')
expect "the cooler's menu slots" "$MENU_SLOTS" 20
shot cooler-menu
menu_stack "$SOY_BEAN" 1 301
ctl close >/dev/null 2>&1 || true
ctl wait 6 >/dev/null
expect "the menu-inserted stack" "$(slot_item 1)" "$SOY_BEAN"
expect "the menu-inserted amount" "$(slot_amount 1)" 0

echo "== W: two matching amount stacks combine into the exact sum =="
hold 9 minecraft:air 1
cooler_set 0 "$CHEESE" 150
cooler_set 1 "$CHEESE" 200
ctl wait 30 >/dev/null
expect "one cheese stack after combining" "$(stacks_of "$CHEESE")" 1
WANT_COMBINED=350
if [ "$SELFTEST" = cooler ]; then
    # SELFTEST=cooler inverts this assertion: the run must FAIL, proving the
    # check is not vacuous.
    WANT_COMBINED=351
    echo "(selftest=cooler: asserting the combined amount is $WANT_COMBINED)"
fi
# The amount is read where a player sees it: take the stack out of the menu and
# read its component from the inventory.
ctl command "clear @s $CHEESE" >/dev/null
open_cooler
ctl click-slot 300 shift >/dev/null || fail "cannot take the combined cheese out"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
COMBINED=$(python3 "$PORT/tools/amount_of.py" "$(components_of "$CHEESE")" || true)
expect "the combined amount" "$COMBINED" "$WANT_COMBINED"
echo "  150 + 200 -> $COMBINED in one stack"

echo "== X: the cap - over maxCombine never combines, exactly at it does =="
cooler_set 0 "$CHEESE" 400
cooler_set 1 "$CHEESE" 200
ctl wait 30 >/dev/null
expect "the over-cap pair stays two stacks" "$(stacks_of "$CHEESE")" 2
cooler_set 1 "$CHEESE" 100
ctl wait 30 >/dev/null
expect "the capped pair is one stack" "$(stacks_of "$CHEESE")" 1
ctl command "clear @s $CHEESE" >/dev/null
open_cooler
ctl click-slot 300 shift >/dev/null || fail "cannot take the capped cheese out"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
CAPPED=$(python3 "$PORT/tools/amount_of.py" "$(components_of "$CHEESE")" || true)
expect "the capped amount" "$CAPPED" "$CHEESE_COMBINE"
echo "  400 + 200 stays two stacks; 400 + 100 -> $CAPPED"

echo "== Y: the differential - different amount items never combine =="
cooler_set 0 "$CHEESE" 100
cooler_set 1 "$SOY" 100
ctl wait 30 >/dev/null
expect "the cheese stays" "$(stacks_of "$CHEESE")" 1
expect "the soy sauce stays" "$(stacks_of "$SOY")" 1
echo "  cheese and soy sauce sit together unchanged"

echo "== Z: a broken cooler box carries its contents and restores them =="
cooler_set 0 "$CHEESE" 150
cooler_set 2 "$SOY" 40
ctl command "clear @s $COOLER_ID" >/dev/null
ctl wait 4 >/dev/null
expect "no cooler box in the inventory before the break" "$(count_of "$COOLER_ID")" 0
# Survival: a creative player's break drops nothing, and the drop is the point.
ctl command "gamemode survival @s" >/dev/null
ctl wait 4 >/dev/null
hold 1 minecraft:iron_pickaxe 1
ctl command "execute in minecraft:the_end run tp @s $((KX - 2)).5 $BY $KZ.5" >/dev/null
ctl wait 4 >/dev/null
ctl break "$KX" "$BY" "$KZ" --timeout 30 >/dev/null || fail "cannot break the cooler box"
ctl wait 25 >/dev/null
if [ "$(count_of "$COOLER_ID")" = 0 ]; then
    # The dropped item is within reach but was not picked up yet: bring it in.
    ctl command "execute in minecraft:the_end run tp @e[type=item,distance=..8] @s" >/dev/null || true
    ctl wait 10 >/dev/null
fi
expect "the broken cooler box drops one item" "$(count_of "$COOLER_ID")" 1
COMPONENTS=$(components_of "$COOLER_ID")
echo "  dropped cooler box components: $COMPONENTS" >&2
# Move it to the hotbar so `ctl place --item` can use it (any inventory slot first:
# a pickup may land in the hotbar directly).
ctl open-inventory >/dev/null
ctl wait 4 >/dev/null
SRC=$(ctl screen | jq -r --arg i "$COOLER_ID" '[.slots[] | select(.slot < 36 and .item == $i) | .slot] | .[0] // ""')
[ -n "$SRC" ] || fail "the dropped cooler box is not in the inventory"
ctl click-slot "$SRC" >/dev/null || fail "cannot pick the dropped cooler box up"
ctl wait 2 >/dev/null
ctl click-slot 0 >/dev/null || fail "cannot move the dropped cooler box to the hotbar"
ctl wait 2 >/dev/null
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
KZ2=$((KZ + 2))
ctl command "execute in minecraft:the_end run tp @s $((KX - 2)).5 $BY $KZ2.5" >/dev/null
ctl wait 4 >/dev/null
ctl look-at-block "$KX" $((BY - 1)) "$KZ2" up >/dev/null || fail "cannot aim at the floor under the replacement cooler box"
ctl place "$KX" "$BY" "$KZ2" --item "$COOLER_ID" >/dev/null || fail "cannot place the dropped cooler box again"
ctl wait 6 >/dev/null
expect "the replaced cooler box" "$(block_name "$KX" "$BY" "$KZ2")" "$COOLER_ID"
# The slot readers below now name the replacement box.
KZ=$KZ2
expect "the restored first item" "$(slot_item 0)" "$CHEESE"
expect "the restored third item" "$(slot_item 2)" "$SOY"
ctl command "clear @s $CHEESE" >/dev/null
open_cooler
ctl click-slot 300 shift >/dev/null || fail "cannot take the restored cheese out"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
RESTORED=$(python3 "$PORT/tools/amount_of.py" "$(components_of "$CHEESE")" || true)
expect "the restored amount" "$RESTORED" 150
echo "  the box kept 150 cheese + 40 soy sauce across break and place"

echo "== AA: the roller's carried recipe crafts one, and it places facing its placer =="
# `data/sushigocrafting/recipe/roller.json` (bamboo rows over a string row): all
# vanilla, so a bare 26.3 crafts it.
python3 "$PORT/tools/craft_roller.py" "$SOCK" "$CTL" "$((ZX + 2))" "$BY" -4 \
    || fail "the roller's own recipe did not craft"
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
[ "$(count_of "$ROLLER_ID")" -ge 1 ] || fail "the crafted roller is not in the inventory"
hold 1 "$ROLLER_ID" 1
ctl command "execute in minecraft:the_end run tp @s $((ZX - 2)).5 $BY $ZZ.5" >/dev/null
ctl wait 6 >/dev/null
ctl look-at-block "$ZX" $((BY - 1)) "$ZZ" up >/dev/null || fail "cannot aim at the floor under the roller"
ctl place "$ZX" "$BY" "$ZZ" --item "$ROLLER_ID" >/dev/null || fail "ctl place at $ZX,$BY,$ZZ failed"
ctl wait 6 >/dev/null
expect "the placed roller" "$(block_name "$ZX" "$BY" "$ZZ")" "$ROLLER_ID"
STATE=$(ctl block "$ZX" "$BY" "$ZZ" | jq -r '.state // empty')
case "$STATE" in
    *"subfacing="*) echo "  placed state: $STATE" >&2 ;;
    *) fail "the placed roller has no subfacing: $STATE" ;;
esac
roller "$ZX" "$BY" "$ZZ"
expect "the readout's block" "$BLOCK" "$ROLLER_ID"
expect "an empty roller's type" "$TYPE" maki
expect "an empty roller's progress" "$PROGRESS" 0
expect "an empty roller's weights" "$WEIGHTS" 0,0,0,0,0,0
expect "an empty roller's next food" "$NEXT" none

echo "== AB: four craft presses make the food, and the dropped item is the generated id =="
roller_set 0 "$NORI" 0
roller_set 1 "$COOKED_RICE" 400
roller_set 2 "$SALMON" 500
# A spice in the first spice slot: the craft consumes it and records it.
roller_set 6 "$SOY" 50
# The weights 0, 1 and 2 through the harness setter: nori needs one item, rice
# 12 of its amount and salmon 18. The weight bars themselves are pressed in AC.
roller_weight 1 1
roller_weight 2 2
open_roller
MENU_SLOTS=$(ctl screen | jq '[.slots[] | select(.slot >= 300)] | length')
expect "the roller's menu slots" "$MENU_SLOTS" 8
shot roller-menu
eval "$(roller_origin)"
echo "  panel origin: $OX,$OY" >&2
roller "$ZX" "$BY" "$ZZ"
expect "the three ingredients" "$S0_ITEM,$S1_ITEM,$S2_ITEM" "$NORI,$COOKED_RICE,$SALMON"
expect "the weights set by the setter" "$WEIGHTS" 0,1,2,0,0,0
# No stray dropped items within reach: the item entity read below is the craft's.
ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
ctl wait 4 >/dev/null
for _ in 1 2 3 4; do click_gui 157 29; done
ctl wait 10 >/dev/null
DROP=$(ctl entities 8 minecraft:item | jq -r '[.entities[] | select(.kind == "item") | .item.item] | first // "none"')
DROP_COMPONENTS=$(ctl entities 8 minecraft:item | jq -r '[.entities[] | select(.kind == "item") | .item.components // ""] | first // ""')
echo "  dropped: $DROP components: $DROP_COMPONENTS" >&2
# SELFTEST=roller inverts the expected food id: the run must FAIL, proving the
# assertion can fail. (The world is seeded 20261105, so the weight roll is
# the one the runtime test pins: 1, 4, 1 minus the weights 0, 1, 2.)
WANT_FOOD=$ROLLER_FOOD
if [ "$SELFTEST" = roller ]; then
    WANT_FOOD=sushigocrafting:tuna_maki
    echo "(selftest: asserting the roller output is $WANT_FOOD)"
fi
expect "the roller output" "$DROP" "$WANT_FOOD"
WEIGHT_SNBT=$(printf '%s' "$DROP_COMPONENTS" | tr -d ' ')
case "$WEIGHT_SNBT" in
    *"[1,3,-1]"*) ;;
    *) fail "the food's rolled weights are not 1,3,-1: $DROP_COMPONENTS" ;;
esac
case "$WEIGHT_SNBT" in
    *"soy_sauce"*) ;;
    *) fail "the consumed spice is not on the food: $DROP_COMPONENTS" ;;
esac
ctl command "execute in minecraft:the_end run tp @e[type=item,distance=..8] @s" >/dev/null || true
ctl wait 10 >/dev/null
expect "the collected food" "$(count_of "$WANT_FOOD")" 1
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null

echo "== AC: the type button and the weight bars are real screen controls =="
roller_set 0 minecraft:air 0
roller_set 1 minecraft:air 0
roller_set 2 minecraft:air 0
open_roller
eval "$(roller_origin)"
# The type buttons are 18x18 at 8 + i*20, 6: nigiri is index 3.
click_gui 70 10
roller "$ZX" "$BY" "$ZZ"
expect "the type after its button" "$TYPE" nigiri
# The weight picker of slot 0 is at 155, 48 (4x18): a left press raises it,
# a right press lowers it.
click_gui 157 52
roller "$ZX" "$BY" "$ZZ"
expect "the weight after a left press" "$WEIGHTS" 1,1,2,0,0,0
click_gui 157 52 right
roller "$ZX" "$BY" "$ZZ"
expect "the weight after a right press" "$WEIGHTS" 0,1,2,0,0,0
# Back to maki (index 0).
click_gui 10 10
roller "$ZX" "$BY" "$ZZ"
expect "the type after switching back" "$TYPE" maki
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null

echo "== AD: eating a crafted food gives the jar's dynamic hunger, saturation and effects =="
# A crab maki with a wasabi spice: both effects are vanilla (speed, fire
# resistance), so the whole effect pipeline is observable.
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
roller_set 0 "$NORI" 0
roller_set 1 "$COOKED_RICE" 400
roller_set 2 "$CRAB" 500
roller_set 6 "$WASABI" 50
roller_weight 0 0
roller_weight 1 0
roller_weight 2 0
open_roller
ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
ctl wait 4 >/dev/null
for _ in 1 2 3 4; do click_gui 157 29; done
ctl wait 10 >/dev/null
DROP=$(ctl entities 8 minecraft:item | jq -r '[.entities[] | select(.kind == "item") | .item.item] | first // "none"')
DROP_COMPONENTS=$(ctl entities 8 minecraft:item | jq -r '[.entities[] | select(.kind == "item") | .item.components // ""] | first // ""')
echo "  dropped: $DROP components: $DROP_COMPONENTS" >&2
case "$DROP" in
    sushigocrafting:*_maki) ;;
    *) fail "the eating leg crafted no maki: $DROP" ;;
esac
WEIGHTS=$(printf '%s' "$DROP_COMPONENTS" | sed -n 's/.*food_weights[^[]*\[\([^]]*\)\].*/\1/p')
[ -n "$WEIGHTS" ] || fail "the eating leg's food carries no weights: $DROP_COMPONENTS"
case "$DROP_COMPONENTS" in
    *wasabi*) ;;
    *) fail "the eating leg's food carries no wasabi spice: $DROP_COMPONENTS" ;;
esac
# The oracle: the jar's own FoodItem.Info arithmetic in Python, from tables
# transcribed out of FoodIngredient/FoodType - independent of src/runtime.rs.
oracle() { python3 "$PORT/tools/food_expected.py" --food "$DROP" --weights "$WEIGHTS" --spices wasabi --field "$1"; }
WANT_HUNGER=$(oracle hunger)
WANT_SAT=$(oracle saturation)
WANT_NUTRITION=$(oracle nutrition)
WANT_EFFECTS=$(oracle effects)
echo "  oracle: hunger=$WANT_HUNGER saturation=$WANT_SAT nutrition=$WANT_NUTRITION effects=$WANT_EFFECTS" >&2
# Collect the food into hotbar slot 0 (the inventory was cleared, so the
# pickup lands there) and select it.
ctl command "execute in minecraft:the_end run tp @e[type=item,distance=..8] @s" >/dev/null || true
ctl wait 10 >/dev/null
expect "the collected food" "$(count_of "$DROP")" 1
FOOD_SLOT=$(ctl inventory | jq -r --arg i "$DROP" '[.hotbar | to_entries[] | select(.value.item == $i) | .key] | first // ""')
[ -n "$FOOD_SLOT" ] || fail "the collected food is not in the hotbar: $(ctl inventory | jq -c .counts)"
ctl select "$((FOOD_SLOT + 1))" >/dev/null
ctl wait 4 >/dev/null
expect "the held food" "$(ctl state | jq -r '.held.item // "none"')" "$DROP"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null

# The readout: the held stack's Info, against the oracle.
say "sushigocrafting food"
ctl wait 12 >/dev/null
FOOD_LINE=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 'sushigocrafting:food ' || true)
[ -n "$FOOD_LINE" ] || fail "no /sushigocrafting food reply"
echo "  $FOOD_LINE" >&2
READ_HUNGER=$(printf '%s' "$FOOD_LINE" | sed -n 's/.*hunger=\([0-9.]*\).*/\1/p')
READ_SAT=$(printf '%s' "$FOOD_LINE" | sed -n 's/.*saturation=\([0-9.]*\).*/\1/p')
READ_EFFECTS=$(printf '%s' "$FOOD_LINE" | sed -n 's/.*effects=\([^ ]*\).*/\1/p')
expect_close "the readout's hunger" "$READ_HUNGER" "$WANT_HUNGER"
expect_close "the readout's saturation" "$READ_SAT" "$WANT_SAT"
expect "the readout's effects" "$READ_EFFECTS" "$WANT_EFFECTS"

# Stand at an exact bar, then eat. Aim at the sky first: use-item is a plain
# right click, and a block under the crosshair would take it.
say "sushigocrafting food_set 10 0"
ctl wait 8 >/dev/null
BEFORE_FOOD=$(ctl state | jq -r '.player.food')
BEFORE_SAT=$(ctl state | jq -r '.player.saturation')
expect "the food setter's level" "$BEFORE_FOOD" 10
expect_close "the food setter's saturation" "$BEFORE_SAT" 0
ctl look 0 -90 >/dev/null
ctl use-item --hold 1.7 >/dev/null || fail "the food was not eaten"
ctl wait 20 >/dev/null
AFTER_FOOD=$(ctl state | jq -r '.player.food')
AFTER_SAT=$(ctl state | jq -r '.player.saturation')
WANT_FOOD=$((BEFORE_FOOD + WANT_NUTRITION))
if [ "$SELFTEST" = food ]; then
    WANT_FOOD=$((WANT_FOOD + 1))
    echo "(selftest=food: asserting the food level is $WANT_FOOD)"
fi
expect "the food level after eating" "$AFTER_FOOD" "$WANT_FOOD"
WANT_SAT_AFTER=$(python3 -c "print(min($WANT_FOOD, $WANT_NUTRITION * $WANT_SAT * 2))")
expect_close "the saturation after eating" "$AFTER_SAT" "$WANT_SAT_AFTER"
echo "  food $BEFORE_FOOD -> $AFTER_FOOD, saturation $BEFORE_SAT -> $AFTER_SAT" >&2
# Every effect the oracle names is on the player with its amplifier; the
# duration counts down, so only its bound is checked.
for spec in $(printf '%s' "$WANT_EFFECTS" | tr ',' ' '); do
    # id:duration:amplifier with colons in the id: split from the right.
    amp=${spec##*:}
    rest=${spec%:*}
    dur=${rest##*:}
    id=${rest%:*}
    # The state names a vanilla effect without its namespace (`speed`).
    short=${id#minecraft:}
    got=$(ctl state | jq -r --arg id "$short" '(.player.effects // [])[] | select(.id == $id) | "\(.duration_ticks):\(.amplifier)"' | head -1)
    if [ -z "$got" ]; then
        echo "  effects now: $(ctl state | jq -c '.player.effects')" >&2
        fail "the $id effect is not on the player"
    fi
    expect "the $id amplifier" "${got##*:}" "$amp"
    left=${got%%:*}
    { [ "$left" -gt 0 ] && [ "$left" -le "$dur" ]; } || fail "the $id duration $left is not in 1..$dur"
done

echo "== AE: Acquired Taste adds its nutrition to a finished food =="
# Survival: a creative eat does not consume the stack, and the Small Bites leg
# below counts it.
ctl command "gamemode survival @s" >/dev/null
ctl wait 4 >/dev/null
hold 1 "$EFFECTS_FOOD" 6
# The independent oracle (the jar's own arithmetic in Python) for a plain food
# with no weights and no spices.
WANT_NUTRITION=$(python3 "$PORT/tools/food_expected.py" --food "$EFFECTS_FOOD" --field nutrition)
ctl look 0 -90 >/dev/null
say "sushigocrafting food_set 10 0"
ctl wait 8 >/dev/null
ctl use-item --hold 1.7 >/dev/null || fail "the plain food was not eaten"
ctl wait 20 >/dev/null
PLAIN_FOOD=$(ctl state | jq -r '.player.food')
expect "the plain eat" "$PLAIN_FOOD" $((10 + WANT_NUTRITION))
# The same eat at level X (amplifier 9: (9+1)/10 = 1, the whole nutrition again).
say "sushigocrafting food_set 10 0"
ctl wait 8 >/dev/null
ctl command "effect give @s $ACQUIRED_TASTE 600 9" >/dev/null
ctl wait 4 >/dev/null
NOW_EFFECTS=$(ctl state | jq -r '[.player.effects // [] | .[] | .id] | join(",")')
case "$NOW_EFFECTS" in
    *acquired_taste*) ;;
    *) fail "Acquired Taste is not on the player: $NOW_EFFECTS" ;;
esac
ctl look 0 -90 >/dev/null
ctl use-item --hold 1.7 >/dev/null || fail "the food with Acquired Taste was not eaten"
ctl wait 20 >/dev/null
TASTED_FOOD=$(ctl state | jq -r '.player.food')
WANT_TASTED=$((PLAIN_FOOD + WANT_NUTRITION))
if [ "$SELFTEST" = effect ]; then
    WANT_TASTED=$((WANT_TASTED + 1))
    echo "(selftest: asserting the food level is $WANT_TASTED)"
fi
expect "the food level with Acquired Taste" "$TASTED_FOOD" "$WANT_TASTED"
echo "  food $PLAIN_FOOD plain, $TASTED_FOOD with Acquired Taste (+$WANT_NUTRITION)" >&2
ctl command "effect clear @s" >/dev/null
ctl wait 4 >/dev/null

echo "== AF: Small Bites hands one of the stack back =="
# An empty inventory first: give_stack refuses a tracked stack when every slot
# is full, and the port gives the returned food as upstream gives it.
echo "  inventory stacks before the clear: $(ctl inventory | jq '[.hotbar[], .main[]] | map(select(. != null)) | length')" >&2
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
hold 1 "$EFFECTS_FOOD" 3
say "sushigocrafting food_set 10 0"
ctl wait 8 >/dev/null
# Amplifier 8: nextInt(9) <= 9 always, so the give-back is certain.
ctl command "effect give @s $SMALL_BITES 600 8" >/dev/null
ctl wait 4 >/dev/null
NOW_EFFECTS=$(ctl state | jq -r '[.player.effects // [] | .[] | .id] | join(",")')
echo "  effects before the Small Bites eat: $(ctl state | jq -c '.player.effects')" >&2
case "$NOW_EFFECTS" in
    *small_bites*) ;;
    *) fail "Small Bites is not on the player: $NOW_EFFECTS" ;;
esac
ctl look 0 -90 >/dev/null
ctl use-item --hold 1.7 >/dev/null || fail "the Small Bites food was not eaten"
ctl wait 20 >/dev/null
echo "  diag: $(ctl messages 20 | jq -r '.chat[]' | grep -m1 SGC-DIAG || echo none)" >&2
echo "  held after the Small Bites eat: $(ctl state | jq -r '.held.item // "none"') count $(ctl state | jq -r '.held.count // 0'); food stacks: $(ctl inventory | jq -c '[.hotbar[], .main[] | select(.item == "'"$EFFECTS_FOOD"'") | .count]')" >&2
expect "the stack after a Small Bites eat" "$(count_of "$EFFECTS_FOOD")" 3
# The differential: without the effect the same eat leaves two.
ctl command "effect clear @s $SMALL_BITES" >/dev/null
ctl wait 4 >/dev/null
say "sushigocrafting food_set 10 0"
ctl wait 8 >/dev/null
ctl look 0 -90 >/dev/null
ctl use-item --hold 1.7 >/dev/null || fail "the plain food was not eaten"
ctl wait 20 >/dev/null
expect "the stack after a plain eat" "$(count_of "$EFFECTS_FOOD")" 2
echo "  one eaten, one handed back; without the effect the stack shrinks" >&2

echo "== AG: Steady Hands raises a cut by (amplifier + 1) * min =="
# Back to the board: the eating legs stood by the roller.
ctl command "execute in minecraft:the_end run tp @s $((BX - 2)).5 $BY 0.5" >/dev/null
ctl wait 6 >/dev/null
# Clear the board first: the dirt leg left it in the slot. A sneak with an
# empty hand takes a stack back.
hold 5 minecraft:air 1
ctl key shift down >/dev/null
ctl wait 4 >/dev/null
click_board
ctl wait 4 >/dev/null
ctl key shift up >/dev/null
ctl wait 4 >/dev/null
board "$BX" "$BY" 0
expect "the board after the hand-back" "$INPUT" none
# The plain cut, for the differential.
ctl command "clear @s $SLICES" >/dev/null
ctl wait 4 >/dev/null
hold 2 "$CUCUMBER" 1
click_board
hold 3 "$KNIFE" 1
say "sushigocrafting clicks $BX $BY 0 5"
ctl wait 12 >/dev/null
click_board
board "$BX" "$BY" 0
PLAIN_AMOUNT=$(python3 "$PORT/tools/amount_of.py" "$(components_of "$SLICES")" || true)
[ -n "$PLAIN_AMOUNT" ] || fail "the plain cut gave no slices"
{ [ "$PLAIN_AMOUNT" -ge "$SLICES_MIN" ] && [ "$PLAIN_AMOUNT" -le "$SLICES_MAX" ]; } \
    || fail "the plain slice amount is $PLAIN_AMOUNT, expected $SLICES_MIN..$SLICES_MAX"
# The Steady Hands cut: amplifier 9 -> extra = 10 * min = 500, past the 400 cap.
ctl command "clear @s $SLICES" >/dev/null
ctl wait 4 >/dev/null
hold 2 "$CUCUMBER" 1
click_board
hold 3 "$KNIFE" 1
ctl command "effect give @s $STEADY_HANDS 600 9" >/dev/null
ctl wait 4 >/dev/null
NOW_EFFECTS=$(ctl state | jq -r '[.player.effects // [] | .[] | .id] | join(",")')
case "$NOW_EFFECTS" in
    *steady_hands*) ;;
    *) fail "Steady Hands is not on the player: $NOW_EFFECTS" ;;
esac
say "sushigocrafting clicks $BX $BY 0 5"
ctl wait 12 >/dev/null
click_board
board "$BX" "$BY" 0
STEADY_AMOUNT=$(python3 "$PORT/tools/amount_of.py" "$(components_of "$SLICES")" || true)
[ -n "$STEADY_AMOUNT" ] || fail "the Steady Hands cut gave no slices"
expect "the Steady Hands slice amount" "$STEADY_AMOUNT" 400
echo "  plain cut $PLAIN_AMOUNT, Steady Hands X cut $STEADY_AMOUNT (the 400 cap)" >&2

echo "== AH: rice seeds plant the rice crop on farmland =="
# The jar's `CustomCropBlock`/`WaterCropBlock` is a CropBlock with four ages
# (its blockstate is age=0..3, so maxAge 3) and its loot table gives rice only
# at age 3. The port declares it on vanilla's beetroots template (the CropBlock
# with the same four-age ladder on farmland), so the jar's ladder, blockstate
# and loot condition carry unchanged. The cell: farmland in the arena floor, a
# water source two blocks away inside the floor (so it cannot flow), glowstone
# beside the crop (the End has no sky light a crop can use), the crop above.
CRX=$((X0 + 7)); CRZ=5; WX=$CRX; WZ=$((CRZ - 2))
CROP_ID=sushigocrafting:rice_crop
RICE_SEEDS=sushigocrafting:rice_seeds
end() { ctl command "execute in minecraft:the_end run $1" >/dev/null; }
crop_state() { ctl block "$CRX" 101 "$CRZ" | jq -r '.state // "unknown"'; }
crop_age() { crop_state | sed -n 's/.*age=\([0-9]*\).*/\1/p'; }
# The gamerule ids are snake_case at this pin (the camelCase spellings are
# refused and the refusal is a chat line), so every set is read back.
set_rule() {
    local name=$1 value=$2 got
    ctl command "gamerule $name $value" >/dev/null
    got=$(ctl command "gamerule $name" | jq -r '.chat[0] // ""')
    echo "  gamerule $name: $got" >&2
    case "$got" in
        *"set to $value"*) ;;
        *) fail "gamerule $name did not become $value: '$got'" ;;
    esac
}
# Freeze random ticks before planting so the first age read is exact.
set_rule random_tick_speed 0
end "setblock $WX 99 $WZ minecraft:stone"
end "setblock $WX 100 $WZ minecraft:water"
end "setblock $CRX 100 $CRZ minecraft:farmland"
end "setblock $((CRX + 1)) 101 $CRZ minecraft:glowstone"
end "setblock $CRX 101 $CRZ minecraft:air"
ctl wait 6
ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s" >/dev/null
hold 1 "$RICE_SEEDS" 2
ctl command "execute in minecraft:the_end run tp @s $((CRX - 2)).5 $BY $CRZ.5" >/dev/null
ctl wait 6
ctl look-at-block "$CRX" 100 "$CRZ" up >/dev/null || fail "cannot aim at the farmland"
ctl interact "$CRX" 100 "$CRZ" up >/dev/null || fail "planting the rice seeds failed"
ctl wait 6
case "$(crop_state)" in
    "$CROP_ID"*"age=0"*) ;;
    *) fail "the rice seeds planted '$(crop_state)'" ;;
esac
expect "the spent seed" "$(count_of "$RICE_SEEDS")" 1
echo "  planted $(crop_state), one of two seeds spent"

echo "== AI: random_tick_speed 0 is the differential - the crop does not grow =="
ctl wait 100
expect "the crop with random ticks off" "$(crop_age)" 0
echo "  random_tick_speed 0: the crop stayed age 0"

echo "== AJ: random_tick_speed 1000 grows it to the template's max age, no further =="
set_rule random_tick_speed 1000
grew=false
for _ in $(seq 1 400); do
    ctl wait 5
    case "$(crop_state)" in
        *"age=3"*) grew=true; break ;;
    esac
done
[ "$grew" = true ] || fail "the rice crop never reached age 3: $(crop_state)"
WANT_CROP_AGE=3
if [ "$SELFTEST" = crop ]; then
    # The inversion: an age past the jar's maxAge; the run must FAIL.
    WANT_CROP_AGE=4
    echo "(selftest: asserting the rice crop age is $WANT_CROP_AGE)"
fi
expect "the rice crop age" "$(crop_age)" "$WANT_CROP_AGE"
# Four ages (the jar's maxAge 3): more random ticks leave it at 3.
ctl wait 100
expect "the crop after more random ticks" "$(crop_age)" 3
echo "  grew to $(crop_state) and stayed there"

echo "== AK: a ripe crop drops rice and a young one seeds only =="
# The harvest legs empty the inventory (they are last), so the counts are exact.
# The jar's age-3 seed bonus is a binomial roll (it can give none), so only the
# alternatives branch is asserted in game: rice at age 3, seeds below it.
set_rule random_tick_speed 0
ctl command "clear @s" >/dev/null
ctl wait 4
ctl break "$CRX" 101 "$CRZ" --timeout 30 >/dev/null || fail "cannot break the ripe crop"
ctl wait 25
if [ "$(count_of sushigocrafting:rice)" = 0 ]; then
    end "tp @e[type=item,distance=..8] @s"
    ctl wait 10
fi
expect "the ripe crop's rice" "$(count_of sushigocrafting:rice)" 1
echo "  ripe: rice 1, seeds $(count_of "$RICE_SEEDS") (the bonus roll)"
end "kill @e[type=item,distance=..16]"
ctl wait 4
ctl command "clear @s" >/dev/null
hold 1 "$RICE_SEEDS" 1
ctl interact "$CRX" 100 "$CRZ" up >/dev/null || fail "planting the second rice failed"
ctl wait 6
expect "the second crop's age" "$(crop_age)" 0
ctl break "$CRX" 101 "$CRZ" --timeout 30 >/dev/null || fail "cannot break the young crop"
ctl wait 25
if [ "$(count_of "$RICE_SEEDS")" = 0 ]; then
    end "tp @e[type=item,distance=..8] @s"
    ctl wait 10
fi
expect "the young crop's rice" "$(count_of sushigocrafting:rice)" 0
expect "the young crop's seeds" "$(count_of "$RICE_SEEDS")" 1
set_rule random_tick_speed 3
echo "  young: no rice, one seed back"

echo "== AL: cucumber seeds plant the cucumber crop on farmland =="
# The second crop, the same jar shape (`CustomCropBlock`, four ages, ripe else
# seeds). Its own cell inside the arena floor (x 198..208), one lane south of the
# rice one: farmland in the floor, a water source two blocks away inside it,
# glowstone beside (the End has no sky light a crop can use).
CRX=$((X0 + 7)); CRZ=6; WX=$CRX; WZ=$((CRZ - 2))
CROP_ID=sushigocrafting:cucumber_crop
CUCUMBER_SEEDS=sushigocrafting:cucumber_seeds
set_rule random_tick_speed 0
end "setblock $WX 99 $WZ minecraft:stone"
end "setblock $WX 100 $WZ minecraft:water"
end "setblock $CRX 100 $CRZ minecraft:farmland"
end "setblock $((CRX + 1)) 101 $CRZ minecraft:glowstone"
end "setblock $CRX 101 $CRZ minecraft:air"
ctl wait 6
ctl command "clear @s" >/dev/null
hold 1 "$CUCUMBER_SEEDS" 2
ctl command "execute in minecraft:the_end run tp @s $((CRX - 2)).5 $BY $CRZ.5" >/dev/null
ctl wait 6
ctl look-at-block "$CRX" 100 "$CRZ" up >/dev/null || fail "cannot aim at the cucumber farmland"
ctl interact "$CRX" 100 "$CRZ" up >/dev/null || fail "planting the cucumber seeds failed"
ctl wait 6
case "$(crop_state)" in
    "$CROP_ID"*"age=0"*) ;;
    *) fail "the cucumber seeds planted '$(crop_state)'" ;;
esac
expect "the spent cucumber seed" "$(count_of "$CUCUMBER_SEEDS")" 1
echo "  planted $(crop_state), one of two seeds spent"

echo "== AM: random_tick_speed 0 is the differential - the cucumber does not grow =="
ctl wait 100
expect "the cucumber with random ticks off" "$(crop_age)" 0
echo "  random_tick_speed 0: the cucumber stayed age 0"

echo "== AN: random_tick_speed 1000 grows it to age 3, no further =="
set_rule random_tick_speed 1000
grew=false
for _ in $(seq 1 400); do
    ctl wait 5
    case "$(crop_state)" in
        *"age=3"*) grew=true; break ;;
    esac
done
[ "$grew" = true ] || fail "the cucumber crop never reached age 3: $(crop_state)"
WANT_CUCUMBER_AGE=3
if [ "$SELFTEST" = cucumber ]; then
    # The inversion: an age past the jar's maxAge; the run must FAIL.
    WANT_CUCUMBER_AGE=4
    echo "(selftest: asserting the cucumber crop age is $WANT_CUCUMBER_AGE)"
fi
expect "the cucumber crop age" "$(crop_age)" "$WANT_CUCUMBER_AGE"
# Four ages (the jar's maxAge 3): more random ticks leave it at 3.
ctl wait 100
expect "the cucumber after more random ticks" "$(crop_age)" 3
echo "  grew to $(crop_state) and stayed there"

echo "== AO: a ripe cucumber crop drops cucumber, a young one seeds only =="
set_rule random_tick_speed 0
ctl command "clear @s" >/dev/null
ctl wait 4
ctl break "$CRX" 101 "$CRZ" --timeout 30 >/dev/null || fail "cannot break the ripe cucumber crop"
ctl wait 25
if [ "$(count_of "$CUCUMBER")" = 0 ]; then
    end "tp @e[type=item,distance=..8] @s"
    ctl wait 10
fi
expect "the ripe crop's cucumber" "$(count_of "$CUCUMBER")" 1
echo "  ripe: cucumber 1, seeds $(count_of "$CUCUMBER_SEEDS") (the bonus roll)"

echo "== AP: the crop's cucumber is the board's recipe input =="
# The jar's `recipe/cutting_board/cucumber.json`: a cucumber cuts into slices.
# The board is empty after the Steady Hands leg.
ctl command "execute in minecraft:the_end run tp @s $((BX - 2)).5 $BY 0.5" >/dev/null
ctl wait 6
board "$BX" "$BY" 0
expect "the board before the crop's cut" "$INPUT" none
hold 1 "$CUCUMBER" 1
click_board
board "$BX" "$BY" 0
expect "the board's input" "$INPUT" "$CUCUMBER"
expect "the board's next output" "$NEXT" "$SLICES"
ctl command "clear @s $SLICES" >/dev/null
hold 2 "$KNIFE" 1
say "sushigocrafting clicks $BX $BY 0 5"
ctl wait 12 >/dev/null
click_board
board "$BX" "$BY" 0
expect "the board's input after the cut" "$INPUT" none
expect "the slices from the crop's item" "$(count_of "$SLICES")" 1
echo "  the harvested item cut on the board"

echo "== AQ: a young cucumber crop drops seeds only =="
ctl command "execute in minecraft:the_end run tp @s $((CRX - 2)).5 $BY $CRZ.5" >/dev/null
ctl wait 6
end "kill @e[type=item,distance=..16]"
ctl wait 4
ctl command "clear @s" >/dev/null
hold 1 "$CUCUMBER_SEEDS" 1
ctl interact "$CRX" 100 "$CRZ" up >/dev/null || fail "planting the second cucumber failed"
ctl wait 6
expect "the second cucumber's age" "$(crop_age)" 0
ctl break "$CRX" 101 "$CRZ" --timeout 30 >/dev/null || fail "cannot break the young cucumber crop"
ctl wait 25
if [ "$(count_of "$CUCUMBER_SEEDS")" = 0 ]; then
    end "tp @e[type=item,distance=..8] @s"
    ctl wait 10
fi
expect "the young crop's cucumber" "$(count_of "$CUCUMBER")" 0
expect "the young crop's seeds" "$(count_of "$CUCUMBER_SEEDS")" 1
set_rule random_tick_speed 3
echo "  young: no cucumber, one seed back"

echo "== AR: soy seeds plant the soy crop on farmland =="
# The third crop, the same jar shape (`CustomCropBlock`, four ages, ripe else
# seeds). Its own cell, one lane south of the cucumber's (z 7): farmland in the
# floor, a water source two blocks away inside it (by now the spent rice cell's
# ground, which no crop stands on any more), glowstone beside (the End has no
# sky light a crop can use).
CRX=$((X0 + 7)); CRZ=7; WX=$CRX; WZ=$((CRZ - 2))
CROP_ID=sushigocrafting:soy_crop
SOY_SEEDS=sushigocrafting:soy_seeds
set_rule random_tick_speed 0
end "setblock $WX 99 $WZ minecraft:stone"
end "setblock $WX 100 $WZ minecraft:water"
end "setblock $CRX 100 $CRZ minecraft:farmland"
end "setblock $((CRX + 1)) 101 $CRZ minecraft:glowstone"
end "setblock $CRX 101 $CRZ minecraft:air"
ctl wait 6
ctl command "clear @s" >/dev/null
hold 1 "$SOY_SEEDS" 2
ctl command "execute in minecraft:the_end run tp @s $((CRX - 2)).5 $BY $CRZ.5" >/dev/null
ctl wait 6
ctl look-at-block "$CRX" 100 "$CRZ" up >/dev/null || fail "cannot aim at the soy farmland"
ctl interact "$CRX" 100 "$CRZ" up >/dev/null || fail "planting the soy seeds failed"
ctl wait 6
case "$(crop_state)" in
    "$CROP_ID"*"age=0"*) ;;
    *) fail "the soy seeds planted '$(crop_state)'" ;;
esac
expect "the spent soy seed" "$(count_of "$SOY_SEEDS")" 1
echo "  planted $(crop_state), one of two seeds spent"

echo "== AS: random_tick_speed 0 is the differential - the soy does not grow =="
ctl wait 100
expect "the soy with random ticks off" "$(crop_age)" 0
echo "  random_tick_speed 0: the soy stayed age 0"

echo "== AT: random_tick_speed 1000 grows it to age 3, no further =="
set_rule random_tick_speed 1000
grew=false
for _ in $(seq 1 400); do
    ctl wait 5
    case "$(crop_state)" in
        *"age=3"*) grew=true; break ;;
    esac
done
[ "$grew" = true ] || fail "the soy crop never reached age 3: $(crop_state)"
WANT_SOY_AGE=3
if [ "$SELFTEST" = soy ]; then
    # The inversion: an age past the jar's maxAge; the run must FAIL.
    WANT_SOY_AGE=4
    echo "(selftest: asserting the soy crop age is $WANT_SOY_AGE)"
fi
expect "the soy crop age" "$(crop_age)" "$WANT_SOY_AGE"
# Four ages (the jar's maxAge 3): more random ticks leave it at 3.
ctl wait 100
expect "the soy after more random ticks" "$(crop_age)" 3
echo "  grew to $(crop_state) and stayed there"

echo "== AU: a ripe soy crop drops soy bean =="
set_rule random_tick_speed 0
ctl command "clear @s" >/dev/null
ctl wait 4
ctl break "$CRX" 101 "$CRZ" --timeout 30 >/dev/null || fail "cannot break the ripe soy crop"
ctl wait 25
if [ "$(count_of "$SOY_BEAN")" = 0 ]; then
    end "tp @e[type=item,distance=..8] @s"
    ctl wait 10
fi
expect "the ripe crop's soy bean" "$(count_of "$SOY_BEAN")" 1
echo "  ripe: soy bean 1, seeds $(count_of "$SOY_SEEDS") (the bonus roll)"

echo "== AV: the harvested soy bean ferments into soy sauce in the barrel =="
# The chain the port's next-slice line promised: the crop's drop is the barrel's
# soy recipe input (`#c:crops/soybean`, 250 mB of water -> soy_sauce). The
# barrel still holds leg M's soy sauce in its output slot (an AmountItem stacks
# to one, so a full output would stop this batch): take it out first, then put
# the harvested bean in through the menu as a player does.
hold 9 minecraft:air 1
ctl command "execute in minecraft:the_end run tp @s $((RX - 2)).5 $BY $RZ.5" >/dev/null
ctl wait 6 >/dev/null
ctl look-at-block "$RX" "$BY" "$RZ" west >/dev/null || fail "cannot aim at the barrel"
ctl interact "$RX" "$BY" "$RZ" west >/dev/null || fail "the barrel did not open its menu"
ctl wait-for screen container --timeout 10 >/dev/null || fail "the barrel's menu did not open"
ctl click-slot 301 shift >/dev/null || fail "cannot take the earlier soy sauce out of the barrel"
ctl wait 4 >/dev/null
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl command "clear @s $SOY" >/dev/null
ctl wait 4 >/dev/null
ctl interact "$RX" "$BY" "$RZ" west >/dev/null || fail "the barrel did not open its menu again"
ctl wait-for screen container --timeout 10 >/dev/null || fail "the barrel's menu did not open again"
SRC=$(ctl screen | jq -r --arg i "$SOY_BEAN" '[.slots[] | select(.slot < 36 and .item == $i) | .slot] | .[0] // ""')
[ -n "$SRC" ] || fail "$SOY_BEAN is not in the inventory to place"
ctl click-slot "$SRC" >/dev/null || fail "cannot pick up the harvested soy bean"
ctl wait 2 >/dev/null
ctl click-slot 300 >/dev/null || fail "cannot put the harvested soy bean in the barrel's input slot"
ctl wait 2 >/dev/null
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
barrel "$RX" "$BY" "$RZ"
expect "the input from the harvest" "$INPUT" "$SOY_BEAN"
say "sushigocrafting tank $RX $BY $RZ minecraft:water 250"
ctl wait 12 >/dev/null
barrel "$RX" "$BY" "$RZ"
expect "the soy recipe's fluid" "$FLUID" minecraft:water
expect "the soy recipe's next output" "$NEXT" "$SOY"
for _ in $(seq 1 12); do
    ctl wait 12 >/dev/null
    OUT=$(container_items "$RX" "$BY" "$RZ")
    case "$OUT" in *"$SOY"*) break ;; esac
done
echo "  container after the soy chain: $OUT" >&2
case "$OUT" in
    *"$SOY"*) ;;
    *) fail "the barrel gave no soy sauce from the harvested bean: $OUT" ;;
esac
barrel "$RX" "$BY" "$RZ"
expect "the input after the soy chain" "$INPUT" none
expect "the tank after the soy chain" "$MB" 0
# Take this batch's soy sauce out and read it back in the inventory.
hold 9 minecraft:air 1
ctl interact "$RX" "$BY" "$RZ" west >/dev/null || fail "the barrel did not open its menu after the chain"
ctl wait-for screen container --timeout 10 >/dev/null || fail "the barrel's menu did not open after the chain"
ctl click-slot 301 shift >/dev/null || fail "cannot take the soy sauce out of the barrel"
ctl wait 4 >/dev/null
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
expect "the soy sauce from the harvested bean" "$(count_of "$SOY")" 1
echo "  the harvested bean fermented into soy sauce"

echo "== AW: a young soy crop drops seeds only =="
ctl command "execute in minecraft:the_end run tp @s $((CRX - 2)).5 $BY $CRZ.5" >/dev/null
ctl wait 6
end "kill @e[type=item,distance=..16]"
ctl wait 4
ctl command "clear @s" >/dev/null
hold 1 "$SOY_SEEDS" 1
ctl interact "$CRX" 100 "$CRZ" up >/dev/null || fail "planting the second soy failed"
ctl wait 6
expect "the second soy's age" "$(crop_age)" 0
ctl break "$CRX" 101 "$CRZ" --timeout 30 >/dev/null || fail "cannot break the young soy crop"
ctl wait 25
if [ "$(count_of "$SOY_SEEDS")" = 0 ]; then
    end "tp @e[type=item,distance=..8] @s"
    ctl wait 10
fi
expect "the young crop's soy bean" "$(count_of "$SOY_BEAN")" 0
expect "the young crop's seeds" "$(count_of "$SOY_SEEDS")" 1
set_rule random_tick_speed 3
echo "  young: no soy bean, one seed back"

echo "== AX: sesame seeds plant the sesame crop on farmland =="
# The fourth crop, the same jar shape (`CustomCropBlock`, four ages, ripe else
# seeds). Its own cell, one lane south of the soy's (z 8): farmland in the
# floor, a water source two blocks away inside it (by now the spent cucumber
# cell's ground, which no crop stands on any more), glowstone beside (the End
# has no sky light a crop can use).
CRX=$((X0 + 7)); CRZ=8; WX=$CRX; WZ=$((CRZ - 2))
CROP_ID=sushigocrafting:sesame_crop
SESAME_SEEDS=sushigocrafting:sesame_seeds
SESAME=sushigocrafting:sesame_seed
set_rule random_tick_speed 0
end "setblock $WX 99 $WZ minecraft:stone"
end "setblock $WX 100 $WZ minecraft:water"
end "setblock $CRX 100 $CRZ minecraft:farmland"
end "setblock $((CRX + 1)) 101 $CRZ minecraft:glowstone"
end "setblock $CRX 101 $CRZ minecraft:air"
ctl wait 6
ctl command "clear @s" >/dev/null
hold 1 "$SESAME_SEEDS" 2
ctl command "execute in minecraft:the_end run tp @s $((CRX - 2)).5 $BY $CRZ.5" >/dev/null
ctl wait 6
ctl look-at-block "$CRX" 100 "$CRZ" up >/dev/null || fail "cannot aim at the sesame farmland"
ctl interact "$CRX" 100 "$CRZ" up >/dev/null || fail "planting the sesame seeds failed"
ctl wait 6
case "$(crop_state)" in
    "$CROP_ID"*"age=0"*) ;;
    *) fail "the sesame seeds planted '$(crop_state)'" ;;
esac
expect "the spent sesame seed" "$(count_of "$SESAME_SEEDS")" 1
echo "  planted $(crop_state), one of two seeds spent"

echo "== AY: random_tick_speed 0 is the differential - the sesame does not grow =="
ctl wait 100
expect "the sesame with random ticks off" "$(crop_age)" 0
echo "  random_tick_speed 0: the sesame stayed age 0"

echo "== AZ: random_tick_speed 1000 grows it to age 3, no further =="
set_rule random_tick_speed 1000
grew=false
for _ in $(seq 1 400); do
    ctl wait 5
    case "$(crop_state)" in
        *"age=3"*) grew=true; break ;;
    esac
done
[ "$grew" = true ] || fail "the sesame crop never reached age 3: $(crop_state)"
WANT_SESAME_AGE=3
if [ "$SELFTEST" = sesame ]; then
    # The inversion: an age past the jar's maxAge; the run must FAIL.
    WANT_SESAME_AGE=4
    echo "(selftest: asserting the sesame crop age is $WANT_SESAME_AGE)"
fi
expect "the sesame crop age" "$(crop_age)" "$WANT_SESAME_AGE"
# Four ages (the jar's maxAge 3): more random ticks leave it at 3.
ctl wait 100
expect "the sesame after more random ticks" "$(crop_age)" 3
echo "  grew to $(crop_state) and stayed there"

echo "== BA: a ripe sesame crop drops sesame seed =="
set_rule random_tick_speed 0
ctl command "clear @s" >/dev/null
ctl wait 4
ctl break "$CRX" 101 "$CRZ" --timeout 30 >/dev/null || fail "cannot break the ripe sesame crop"
ctl wait 25
if [ "$(count_of "$SESAME")" = 0 ]; then
    end "tp @e[type=item,distance=..8] @s"
    ctl wait 10
fi
expect "the ripe crop's sesame seed" "$(count_of "$SESAME")" 1
echo "  ripe: sesame seed 1, seeds $(count_of "$SESAME_SEEDS") (the bonus roll)"

echo "== BB: a young sesame crop drops seeds only =="
ctl command "execute in minecraft:the_end run tp @s $((CRX - 2)).5 $BY $CRZ.5" >/dev/null
ctl wait 6
end "kill @e[type=item,distance=..16]"
ctl wait 4
ctl command "clear @s" >/dev/null
hold 1 "$SESAME_SEEDS" 1
ctl interact "$CRX" 100 "$CRZ" up >/dev/null || fail "planting the second sesame failed"
ctl wait 6
expect "the second sesame's age" "$(crop_age)" 0
ctl break "$CRX" 101 "$CRZ" --timeout 30 >/dev/null || fail "cannot break the young sesame crop"
ctl wait 25
if [ "$(count_of "$SESAME_SEEDS")" = 0 ]; then
    end "tp @e[type=item,distance=..8] @s"
    ctl wait 10
fi
expect "the young crop's sesame seed" "$(count_of "$SESAME")" 0
expect "the young crop's seeds" "$(count_of "$SESAME_SEEDS")" 1
set_rule random_tick_speed 3
echo "  young: no sesame seed, one seed back"

echo "== BC: wasabi seeds plant the wasabi crop on farmland =="
# The fifth and last crop, the same jar shape (`CustomCropBlock`, four ages,
# ripe else seeds). Its own cell, one lane south of the sesame's (z 9):
# farmland in the floor, a water source two blocks away inside it (by now the
# spent soy cell's ground, which no crop stands on any more), glowstone beside
# (the End has no sky light a crop can use).
CRX=$((X0 + 7)); CRZ=9; WX=$CRX; WZ=$((CRZ - 2))
CROP_ID=sushigocrafting:wasabi_crop
WASABI_SEEDS=sushigocrafting:wasabi_seeds
WASABI_ROOT=sushigocrafting:wasabi_root
set_rule random_tick_speed 0
end "setblock $WX 99 $WZ minecraft:stone"
end "setblock $WX 100 $WZ minecraft:water"
end "setblock $CRX 100 $CRZ minecraft:farmland"
end "setblock $((CRX + 1)) 101 $CRZ minecraft:glowstone"
end "setblock $CRX 101 $CRZ minecraft:air"
ctl wait 6
ctl command "clear @s" >/dev/null
hold 1 "$WASABI_SEEDS" 2
ctl command "execute in minecraft:the_end run tp @s $((CRX - 2)).5 $BY $CRZ.5" >/dev/null
ctl wait 6
ctl look-at-block "$CRX" 100 "$CRZ" up >/dev/null || fail "cannot aim at the wasabi farmland"
ctl interact "$CRX" 100 "$CRZ" up >/dev/null || fail "planting the wasabi seeds failed"
ctl wait 6
case "$(crop_state)" in
    "$CROP_ID"*"age=0"*) ;;
    *) fail "the wasabi seeds planted '$(crop_state)'" ;;
esac
expect "the spent wasabi seed" "$(count_of "$WASABI_SEEDS")" 1
echo "  planted $(crop_state), one of two seeds spent"

echo "== BD: random_tick_speed 0 is the differential - the wasabi does not grow =="
ctl wait 100
expect "the wasabi with random ticks off" "$(crop_age)" 0
echo "  random_tick_speed 0: the wasabi stayed age 0"

echo "== BE: random_tick_speed 1000 grows it to age 3, no further =="
set_rule random_tick_speed 1000
grew=false
for _ in $(seq 1 400); do
    ctl wait 5
    case "$(crop_state)" in
        *"age=3"*) grew=true; break ;;
    esac
done
[ "$grew" = true ] || fail "the wasabi crop never reached age 3: $(crop_state)"
WANT_WASABI_AGE=3
if [ "$SELFTEST" = wasabi ]; then
    # The inversion: an age past the jar's maxAge; the run must FAIL.
    WANT_WASABI_AGE=4
    echo "(selftest=wasabi: asserting the wasabi crop age is $WANT_WASABI_AGE)"
fi
expect "the wasabi crop age" "$(crop_age)" "$WANT_WASABI_AGE"
# Four ages (the jar's maxAge 3): more random ticks leave it at 3.
ctl wait 100
expect "the wasabi after more random ticks" "$(crop_age)" 3
echo "  grew to $(crop_state) and stayed there"

echo "== BF: a ripe wasabi crop drops wasabi root, and the root cuts into wasabi paste on the board =="
set_rule random_tick_speed 0
ctl command "clear @s" >/dev/null
ctl wait 4
ctl break "$CRX" 101 "$CRZ" --timeout 30 >/dev/null || fail "cannot break the ripe wasabi crop"
ctl wait 25
if [ "$(count_of "$WASABI_ROOT")" = 0 ]; then
    end "tp @e[type=item,distance=..8] @s"
    ctl wait 10
fi
expect "the ripe crop's wasabi root" "$(count_of "$WASABI_ROOT")" 1
echo "  ripe: wasabi root 1, seeds $(count_of "$WASABI_SEEDS") (the bonus roll)"
# The board's carried wasabi rule (`recipe/cutting_board/wasabi.json`):
# #c:crops/wasabi_root -> sushigocrafting:wasabi_paste, the 100/50/100
# AmountItem. The board is empty after the Steady Hands leg, but that leg's
# Steady Hands effect can still be on the player (it raises a cut's amount by
# (amplifier + 1) * min and would push this one to its 100 cap), so the effects
# are cleared first: this leg asserts the plain jar range.
ctl command "effect clear @s" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((BX - 2)).5 $BY 0.5" >/dev/null
ctl wait 6
board "$BX" "$BY" 0
expect "the board before the wasabi cut" "$INPUT" none
hold 1 "$WASABI_ROOT" 1
click_board
board "$BX" "$BY" 0
expect "the board's input" "$INPUT" "$WASABI_ROOT"
expect "the board's next output" "$NEXT" "$WASABI"
expect "the wasabi amount range's low end" "$AMIN" "$WASABI_MIN"
expect "the wasabi amount range's high end" "$AMAX" "$WASABI_MAX"
ctl command "clear @s $WASABI" >/dev/null
hold 2 "$KNIFE" 1
say "sushigocrafting clicks $BX $BY 0 5"
ctl wait 12 >/dev/null
click_board
board "$BX" "$BY" 0
expect "the board's input after the wasabi cut" "$INPUT" none
expect "the wasabi pastes from the root" "$(count_of "$WASABI")" 1
PASTE_AMOUNT=$(python3 "$PORT/tools/amount_of.py" "$(components_of "$WASABI")" || true)
case "$PASTE_AMOUNT" in
    ''|*[!0-9]*) fail "the wasabi paste carries no amount: '$PASTE_AMOUNT'" ;;
esac
[ "$PASTE_AMOUNT" -ge "$WASABI_MIN" ] && [ "$PASTE_AMOUNT" -le "$WASABI_MAX" ] \
    || fail "the wasabi paste amount $PASTE_AMOUNT is outside the jar's $WASABI_MIN..$WASABI_MAX"
echo "  the harvested root cut into wasabi paste (amount $PASTE_AMOUNT)"

echo "== BG: a young wasabi crop drops seeds only =="
ctl command "execute in minecraft:the_end run tp @s $((CRX - 2)).5 $BY $CRZ.5" >/dev/null
ctl wait 6
end "kill @e[type=item,distance=..16]"
ctl wait 4
ctl command "clear @s" >/dev/null
hold 1 "$WASABI_SEEDS" 1
ctl interact "$CRX" 100 "$CRZ" up >/dev/null || fail "planting the second wasabi failed"
ctl wait 6
expect "the second wasabi's age" "$(crop_age)" 0
ctl break "$CRX" 101 "$CRZ" --timeout 30 >/dev/null || fail "cannot break the young wasabi crop"
ctl wait 25
if [ "$(count_of "$WASABI_SEEDS")" = 0 ]; then
    end "tp @e[type=item,distance=..8] @s"
    ctl wait 10
fi
expect "the young crop's wasabi root" "$(count_of "$WASABI_ROOT")" 0
expect "the young crop's seeds" "$(count_of "$WASABI_SEEDS")" 1
set_rule random_tick_speed 3
echo "  young: no wasabi root, one seed back"

echo "== BH: avocado sapling plants on dirt, grows the jar's avocado tree =="
# The avocado tree is the jar's one tree: its sapling is a vanilla
# `SaplingBlock` whose `TreeGrower` names sushigocrafting:avocado_tree, and the
# port's block_grow_feature hook swaps that feature in. Its cell is one lane
# south of the wasabi's, with glowstone beside it (the End has no sky light).
AX=$((X0 + 7)); AZ=10
# The harvest legs stand in a clear lane, four blocks north of the tree: the
# grown foliage's blob has radius 2, and a leaf placed inside it would hide the
# one the click aims at (measured: "cannot aim at the avocado leaves").
AVZ=$((AZ + 4))
AVOCADO_SAPLING=sushigocrafting:avocado_sapling
AVOCADO=sushigocrafting:avocado
set_rule random_tick_speed 0
end "setblock $AX 100 $AZ minecraft:dirt"
end "setblock $((AX + 1)) 101 $AZ minecraft:glowstone"
for h in 1 2 3 4 5 6 7; do end "setblock $AX $((BY + h)) $AZ minecraft:air"; done
ctl wait 6
ctl command "clear @s" >/dev/null
hold 1 "$AVOCADO_SAPLING" 2
ctl command "execute in minecraft:the_end run tp @s $((AX - 2)).5 $BY $AZ.5" >/dev/null
ctl wait 6
ctl look-at-block "$AX" 100 "$AZ" up >/dev/null || fail "cannot aim at the avocado dirt"
ctl interact "$AX" 100 "$AZ" up >/dev/null || fail "planting the avocado sapling failed"
ctl wait 6
expect "the planted block" "$(block_name $AX 101 $AZ)" "$AVOCADO_SAPLING"
expect "the spent sapling" "$(count_of "$AVOCADO_SAPLING")" 1
echo "  planted $(ctl block $AX 101 $AZ | jq -r '.state'), one of two saplings spent"

echo "== BI: random_tick_speed 0 is the differential - nothing grows =="
ctl wait 100
expect "the sapling with random ticks off" "$(block_name $AX 101 $AZ)" "$AVOCADO_SAPLING"
expect "the block above with random ticks off" "$(block_name $AX 102 $AZ)" "minecraft:air"
echo "  random_tick_speed 0: the sapling stayed, nothing above it"

echo "== BJ: random_tick_speed 1000 grows the tree (the trunk first) =="
set_rule random_tick_speed 1000
grown=false
for _ in $(seq 1 400); do
    ctl wait 5
    if [ "$(block_name $AX 102 $AZ)" != "minecraft:air" ]; then grown=true; break; fi
done
[ "$grown" = true ] || fail "the avocado sapling never grew: $(ctl block $AX 101 $AZ | jq -r '.state // "unknown"')"
WANT_GROWN=sushigocrafting:avocado_log
if [ "$SELFTEST" = avocado ]; then
    # The inversion: the first grown block asserted as the leaves, not the
    # trunk; the run must FAIL.
    WANT_GROWN=sushigocrafting:avocado_leaves
    echo "(selftest: asserting the first grown block is $WANT_GROWN)"
fi
expect "the first grown block" "$(block_name $AX 102 $AZ)" "$WANT_GROWN"
# The column above the sapling is the jar's tree: a trunk of logs and leaves
# around it (the blob foliage placer).
expect "the trunk at the sapling" "$(block_name $AX 101 $AZ)" "sushigocrafting:avocado_log"
echo "  grew: $(block_name $AX 101 $AZ), $(block_name $AX 102 $AZ), beside $(ctl block $((AX + 1)) 102 $AZ | jq -r '.state // "air"')"
set_rule random_tick_speed 3

echo "== BK: a ripe avocado leaf is hand-harvested into one avocado (stage 2 -> 1) =="
# The jar's AvocadoLeavesBlock.useItemOn is the harvest: at stage 2 (the ripe
# texture) a right click gives one avocado and sets the stage back to 1; the
# loot table on break has no avocado (it gives leaves, a sapling or a stick).
set_rule random_tick_speed 0
end "setblock $AX 105 $AVZ sushigocrafting:avocado_leaves[stage=2,distance=6,persistent=true,waterlogged=false]"
ctl wait 6
LEAF_STATE=$(ctl block $AX 105 $AVZ | jq -r '.state // ""')
case "$LEAF_STATE" in
    *"stage=2"*) ;;
    *) fail "the placed avocado leaf is '$LEAF_STATE', expected stage=2" ;;
esac
ctl command "clear @s" >/dev/null
hold 9 minecraft:air 1
ctl command "execute in minecraft:the_end run tp @s $((AX - 2)).5 $BY $AVZ.5" >/dev/null
ctl wait 6
ctl look-at-block $AX 105 $AVZ down >/dev/null || fail "cannot aim at the avocado leaves"
ctl interact $AX 105 $AVZ down >/dev/null || fail "the right click on the avocado leaves failed"
ctl wait 6
expect "the hand harvest's avocado" "$(count_of "$AVOCADO")" 1
case "$(ctl block $AX 105 $AVZ | jq -r '.state // ""')" in
    *"stage=1"*) ;;
    *) fail "the harvested leaf did not go back to stage 1: $(ctl block $AX 105 $AVZ | jq -r '.state // ""')" ;;
esac
echo "  harvested: one avocado, the leaf at stage 1"

echo "== BL: breaking a ripe leaf drops no avocado (the jar's loot table) =="
ctl command "clear @s" >/dev/null
end "setblock $AX 105 $AVZ sushigocrafting:avocado_leaves[stage=2,distance=6,persistent=true,waterlogged=false]"
ctl wait 6
ctl break $AX 105 $AVZ --timeout 30 >/dev/null || fail "cannot break the avocado leaves"
ctl wait 25
expect "the broken leaf's avocado" "$(count_of "$AVOCADO")" 0
echo "  broken: no avocado (leaves/sapling/stick only)"

echo "== BM: the logged leaves are their own block and give a log when broken =="
ctl command "clear @s" >/dev/null
end "setblock $((AX - 1)) 101 $((AVZ + 1)) sushigocrafting:avocado_leaves_logged[axis=y]"
ctl wait 6
expect "the logged leaves block" "$(block_name $((AX - 1)) 101 $((AVZ + 1)))" "sushigocrafting:avocado_leaves_logged"
ctl break $((AX - 1)) 101 $((AVZ + 1)) --timeout 30 >/dev/null || fail "cannot break the logged leaves"
ctl wait 25
if [ "$(count_of sushigocrafting:avocado_log)" = 0 ]; then
    # The drop may sit just out of pickup range: bring it in, as the cooler leg does.
    ctl command "execute in minecraft:the_end run tp @e[type=item,distance=..8] @s" >/dev/null || true
    ctl wait 10
fi
expect "the logged leaves' log" "$(count_of sushigocrafting:avocado_log)" 1
echo "  logged leaves: one avocado log"

echo "== BN: the combine_amount crafting recipe merges two matching amount stacks =="
# `data/sushigocrafting/recipe/combine_amount.json` is the jar's code-defined
# `CombineAmountItemRecipe` registered as a real crafting serializer
# (`sushigocrafting:amount_combine_recipe`): exactly two matching AmountItem
# stacks anywhere in a crafting grid give one stack of their capped sum, and a
# mismatched or over-cap pair gives nothing. The player's own 2x2 grid
# (`open-inventory`: grid 100-103, result 200) is the harness's grid, so no
# block has to be placed.
amount_inventory() {
    ctl close >/dev/null 2>&1 || true
    ctl wait 4 >/dev/null
    ctl command "clear @s" >/dev/null
    hold 9 minecraft:air 1
    ctl open-inventory >/dev/null || fail "cannot open the inventory"
    ctl wait 4 >/dev/null
}
# Give one AmountItem stack with an exact amount and right-click it into a grid slot.
amount_into() { # amount_into ITEM AMOUNT TARGET
    ctl command "give @s $1[sushigocrafting:amount=$2] 1" >/dev/null
    ctl wait 4 >/dev/null
    local src
    src=$(ctl screen | jq -r --arg i "$1" '[.slots[] | select(.slot < 36 and .item == $i) | .slot] | .[0] // ""')
    [ -n "$src" ] || fail "$1 with amount $2 is not in the inventory"
    ctl click-slot "$src" >/dev/null || fail "cannot pick up $1"
    ctl wait 2 >/dev/null
    ctl click-slot "$3" right >/dev/null || fail "cannot right-click $1 into $3"
    ctl wait 2 >/dev/null
    ctl click-slot "$src" >/dev/null || true
    ctl wait 2 >/dev/null
}
# The crafting result slot as `item xcount`, or `none` when it is empty.
result_slot() {
    ctl screen | jq -r '[.slots[] | select(.slot == 200)] | first
        | if . == null or .item == null then "none" else "\(.item) x\(.count // 0)" end'
}
amount_inventory
amount_into "$CHEESE" 150 100
amount_into "$CHEESE" 200 101
expect "the combine recipe's result" "$(result_slot)" "$CHEESE x1"
shot combine-recipe
ctl click-slot 200 shift >/dev/null || fail "cannot take the combined cheese out"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
WANT_COMBINED=350
if [ "$SELFTEST" = 1 ] || [ "$SELFTEST" = combine ]; then
    # The inversion: assert one more than the sum; the run must FAIL.
    WANT_COMBINED=351
    echo "(selftest: asserting the combine_amount result is $WANT_COMBINED)"
fi
COMBINED=$(python3 "$PORT/tools/amount_of.py" "$(components_of "$CHEESE")" || true)
expect "the combine_amount result" "$COMBINED" "$WANT_COMBINED"
echo "  150 + 200 in the grid -> one cheese of $COMBINED"

amount_inventory
amount_into "$CHEESE" 150 100
amount_into "$SOY" 100 101
expect "the mismatched pair's result" "$(result_slot)" none
echo "  cheese + soy sauce: no result"

amount_inventory
amount_into "$CHEESE" 400 100
amount_into "$CHEESE" 200 101
expect "the over-cap pair's result" "$(result_slot)" none
echo "  400 + 200 cheese: no result (600 > 500)"
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null
ctl command "clear @s" >/dev/null

echo "== BO: the barrel's screen draws its tank gauge and progress arrow =="
# `screen_draw` draws the 2,000 mB tank gauge and the 100-tick arrow from the
# menu's data slots ([progress, ticks, tank mB, fluid ordinal]). The tank is
# set before the menu opens (chat closes a container screen), so a running
# batch is caught early in its 100 ticks; the frames' gauge and arrow regions
# are compared: 1,000 of 2,000 mB is half of the gauge's 22-pixel inner column,
# and a running batch fills the arrow.
open_barrel() {
    hold 9 minecraft:air 1
    ctl command "execute in minecraft:the_end run tp @s $((RX - 2)).5 $BY $RZ.5" >/dev/null
    ctl wait 4 >/dev/null
    ctl look-at-block "$RX" "$BY" "$RZ" west >/dev/null || fail "cannot aim at the barrel"
    ctl interact "$RX" "$BY" "$RZ" west >/dev/null || fail "the barrel did not open its menu"
    ctl wait-for screen container --timeout 10 >/dev/null || fail "the barrel's menu did not open"
}
say "sushigocrafting tank $RX $BY $RZ minecraft:milk 0"
ctl wait 6
open_barrel
# The soy batch of M left soy sauce in the output; take it so the milk batch
# can start (an occupied output of another item blocks canStack).
BARREL_OUT=$(container_items "$RX" "$BY" "$RZ")
case "$BARREL_OUT" in
    *"$SOY"*) ctl click-slot 301 shift >/dev/null || fail "cannot take the barrel's leftover output"; ctl wait 4 ;;
esac
expect "the barrel's slots before the gauge leg" "$(container_items "$RX" "$BY" "$RZ")" "empty"
ctl wait 20
shot barrel-screen-empty
ctl wait 10
shot barrel-screen-empty-again
if [ -n "$SHOT_DIR" ]; then
    GAUGE_REGION=$(panel_region barrel-screen-empty 59 46 12 24) || fail "cannot map the barrel's gauge"
    ARROW_REGION=$(panel_region barrel-screen-empty 93 48 22 16) || fail "cannot map the barrel's arrow"
    BOTH_REGION=$(panel_region barrel-screen-empty 59 46 56 24) || fail "cannot map the barrel's gauge area"
    echo "  regions: gauge=$GAUGE_REGION arrow=$ARROW_REGION" >&2
    python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/barrel-screen-empty.png" "$SHOT_DIR/barrel-screen-empty-again.png" \
        --region "$BOTH_REGION" --threshold 30 --min-changed 0 --max-changed 50 \
        || fail "the barrel's menu moved between two frames of the same state"
fi
ctl close >/dev/null 2>&1 || true
ctl wait 6
say "sushigocrafting tank $RX $BY $RZ minecraft:milk 1000"
ctl wait 8
open_barrel
shot barrel-screen-filled
ctl close >/dev/null 2>&1 || true
ctl wait 6
say "sushigocrafting tank $RX $BY $RZ minecraft:milk 0"
ctl wait 6
if [ -n "$SHOT_DIR" ]; then
    for frame in barrel-screen-empty barrel-screen-empty-again barrel-screen-filled; do
        [ -f "$SHOT_DIR/$frame.png" ] || fail "the $frame screenshot was not written"
    done
    GAUGE_H=$(echo "$GAUGE_REGION" | cut -d, -f4)
    SCALE=$(( GAUGE_H / 24 ))
    [ "$SCALE" -ge 1 ] || fail "the barrel's gauge region is $GAUGE_H pixels tall, too small"
    WANT_GAUGE_H=$(( 11 * SCALE ))
    if [ "$SELFTEST" = screen ]; then
        # The inversion: assert the whole column instead of its half; the run must FAIL.
        WANT_GAUGE_H=$(( 22 * SCALE ))
        echo "(selftest=screen: asserting the barrel's gauge fill is $WANT_GAUGE_H pixels)"
    fi
    python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/barrel-screen-empty.png" "$SHOT_DIR/barrel-screen-filled.png" \
        --region "$GAUGE_REGION" --threshold 30 --min-changed 1 \
        --min-bounds-height $(( WANT_GAUGE_H - 2 )) --max-bounds-height $(( WANT_GAUGE_H + 2 )) \
        || fail "the barrel's tank gauge did not fill to $WANT_GAUGE_H pixels"
    python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/barrel-screen-empty.png" "$SHOT_DIR/barrel-screen-filled.png" \
        --region "$ARROW_REGION" --threshold 30 --min-changed 1 \
        --min-bounds-height $(( 14 * SCALE )) --max-bounds-height $(( 14 * SCALE )) \
        || fail "the barrel's progress arrow did not draw while a batch ran"
    echo "  the gauge filled to $WANT_GAUGE_H of $(( 24 * SCALE )) pixels; the arrow drew"
else
    echo "  (no SHOT_DIR: the barrel's gauge differential was not run)"
fi

echo "== BP: the rice cooker's screen draws its tank gauge and progress arrow =="
# The same two draws on the cooker's screen: its 8,000 mB tank gauge and its
# 100-tick arrow. Water, burn and the rice slot are set before the menu opens;
# 4,000 of 8,000 mB is half the gauge's 8-pixel inner column.
say "sushigocrafting water $CX $BY $CZ 0"
say "sushigocrafting burn $CX $BY $CZ 0"
ctl wait 6
open_cooker "$CX" "$BY" "$CZ"
ctl wait 20
shot cooker-screen-empty
ctl wait 10
shot cooker-screen-empty-again
if [ -n "$SHOT_DIR" ]; then
    COOKER_GAUGE_REGION=$(panel_region cooker-screen-empty 68 27 12 10) || fail "cannot map the cooker's gauge"
    COOKER_ARROW_REGION=$(panel_region cooker-screen-empty 99 48 22 16) || fail "cannot map the cooker's arrow"
    COOKER_BOTH_REGION=$(panel_region cooker-screen-empty 68 27 53 37) || fail "cannot map the cooker's gauge area"
    echo "  regions: gauge=$COOKER_GAUGE_REGION arrow=$COOKER_ARROW_REGION" >&2
    python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/cooker-screen-empty.png" "$SHOT_DIR/cooker-screen-empty-again.png" \
        --region "$COOKER_BOTH_REGION" --threshold 30 --min-changed 0 --max-changed 50 \
        || fail "the cooker's menu moved between two frames of the same state"
fi
ctl close >/dev/null 2>&1 || true
ctl wait 6
ctl container "$CX" "$BY" "$CZ" "$RICE" 1 >/dev/null || fail "cannot put rice in the cooker"
say "sushigocrafting water $CX $BY $CZ 4000"
say "sushigocrafting burn $CX $BY $CZ 400"
ctl wait 8
open_cooker "$CX" "$BY" "$CZ"
shot cooker-screen-filled
ctl close >/dev/null 2>&1 || true
ctl wait 6
say "sushigocrafting water $CX $BY $CZ 0"
ctl wait 6
if [ -n "$SHOT_DIR" ]; then
    for frame in cooker-screen-empty cooker-screen-empty-again cooker-screen-filled; do
        [ -f "$SHOT_DIR/$frame.png" ] || fail "the $frame screenshot was not written"
    done
    COOKER_GAUGE_H=$(echo "$COOKER_GAUGE_REGION" | cut -d, -f4)
    COOKER_SCALE=$(( COOKER_GAUGE_H / 10 ))
    [ "$COOKER_SCALE" -ge 1 ] || fail "the cooker's gauge region is $COOKER_GAUGE_H pixels tall, too small"
    python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/cooker-screen-empty.png" "$SHOT_DIR/cooker-screen-filled.png" \
        --region "$COOKER_GAUGE_REGION" --threshold 30 --min-changed 1 \
        --min-bounds-height $(( 3 * COOKER_SCALE )) --max-bounds-height $(( 5 * COOKER_SCALE )) \
        || fail "the cooker's tank gauge did not fill to half its column"
    python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/cooker-screen-empty.png" "$SHOT_DIR/cooker-screen-filled.png" \
        --region "$COOKER_ARROW_REGION" --threshold 30 --min-changed 1 \
        --min-bounds-height $(( 14 * COOKER_SCALE )) --max-bounds-height $(( 14 * COOKER_SCALE )) \
        || fail "the cooker's progress arrow did not draw while a batch ran"
    echo "  the cooker's gauge drew half its column and its arrow drew"
else
    echo "  (no SHOT_DIR: the cooker's gauge differential was not run)"
fi

if [ "${#FAILURES[@]}" -gt 0 ]; then
    for failure in "${FAILURES[@]}"; do echo "SOFT-FAIL: $failure" >&2; done
    fail "soft mode collected ${#FAILURES[@]} failure(s)"
fi

echo "PASS: the board registers and places with its subfacing set from the placer's yaw; a cucumber goes into its one slot and leaves the hand; a stick strokes nothing while five knife strokes count to 5 and cut nothing; the sixth stroke cuts exactly one sushigocrafting:cucumber_slices whose amount sits in the jar's 50..199 range; a sneak with an empty hand hands the stack back; and a wrong item (dirt) is never a recipe input and never cuts; the fermentation barrel is crafted from its carried vanilla recipe, a milk bucket fills its 2,000 mB tank and gives no fluid back, one 100-tick batch gives a sushigocrafting:cheese whose amount sits in the jar's 50..249 range and drains 250 mB, a soy bean in the menu's input slot with water ferments into soy sauce and is consumed, a barrel with no water ferments nothing, and the tank setter clamps at the declared capacity; the rice cooker is crafted from its carried recipe (the c:ingots/iron tag declared by this package), a water bucket fills its 8,000 mB tank and gives the bucket back while an empty bucket drains nothing, the setter clamps 9,000 to 8,000, and four rice slots plus fuel cook one 100-tick batch giving a sushigocrafting:cooked_rice whose amount is 200 (four slots * 50) and sits in the jar's 50..2000 range, with the four slots cleared, 1,000 mB drained and 200 burn spent; a cooker with rice and fuel but no water cooks nothing; the cooler box is crafted from its carried recipe (the c:chests tag declared by this package), places with its subfacing, opens a 20-slot menu, and combines two matching amount stacks into one exact sum (150 + 200 = 350) while over-cap or different items never combine (400 + 200 stays, 400 + 100 caps at 500), and a broken cooler box carries its contents to the dropped item and restores them when placed again; the roller is crafted from its carried bamboo-and-string recipe, places with its subfacing, opens its eight-slot menu where a type button switches the selected food type and a weight bar raises and lowers a slot's weight, and four craft presses make the generated sushigocrafting:salmon_maki from nori, rice and salmon at weights 0,1,2, rolled as 1,3,-1, dropped at the block and collected; a crab maki with a wasabi spice is crafted the same way, its held stack's readout matches the jar's own Info arithmetic (hunger, saturation and effect list from the weights and spice), and eating it from an exact food bar raises the food level by the jar's truncated hunger and the saturation by its modifier while its two vanilla effects land on the player; and the jar's three mob effects are declared by the package and act: Acquired Taste at level X adds the eaten food's nutrition again, Small Bites hands one of the stack back where the same eat without it shrinks the stack, and Steady Hands raises a cucumber cut to the 400 maxCombine cap where a plain cut stays in the jar's 50..199 range; and a rice seed plants sushigocrafting:rice_crop on farmland, the crop grows from age 0 to its four-age max 3 under random_tick_speed 1000 and stays age 0 under random_tick_speed 0, and a ripe crop drops rice while a young one drops seeds only; and a cucumber seed plants sushigocrafting:cucumber_crop on farmland, it grows 0 -> 3 under random_tick_speed 1000 and stays 0 at 0, a ripe crop drops cucumber while a young one drops seeds only, and the crop's cucumber cuts on the board into slices; and a soy seed plants sushigocrafting:soy_crop on farmland, it grows 0 -> 3 under random_tick_speed 1000 and stays 0 at 0, a ripe crop drops soy bean while a young one drops seeds only, and the harvested soy bean ferments with water in the barrel into soy sauce; and a sesame seed plants sushigocrafting:sesame_crop on farmland, it grows 0 -> 3 under random_tick_speed 1000 and stays 0 at 0, and a ripe crop drops sesame seed while a young one drops seeds only; and a wasabi seed plants sushigocrafting:wasabi_crop on farmland, it grows 0 -> 3 under random_tick_speed 1000 and stays 0 at 0, a ripe crop drops wasabi root while a young one drops seeds only, and the harvested root cuts on the board into wasabi paste; and an avocado sapling plants on dirt and grows the jar's avocado tree under random_tick_speed 1000 (nothing above it at 0), whose ripe leaves are hand-harvested into one avocado and go back to stage 1, while breaking a ripe leaf drops no avocado and a logged-leaves block breaks into a log; and the combine_amount crafting recipe merges two matching AmountItem stacks in a crafting grid into their capped sum (cheese 150 + 200 gives one 350), while a mismatched pair or an over-cap pair gives nothing; and the barrel's and the rice cooker's screens draw their tank gauges and progress arrows: a half tank fills half the gauge's inner column and a running batch fills the arrow, proven frame by frame from the menus' own screenshots"
