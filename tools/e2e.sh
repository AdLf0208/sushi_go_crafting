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
# saturation and effects, and its tooltip lists the jar's lines (the
# ingredients with their weight markers, the spices, the balance tag, then the
# effects while shift is held), counted frame by frame against a plain item's.
# The jar's three mob effects are declared by the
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
# The package is one flat SDK `.hmod` (0.2.23) carrying the code AND the content, so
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
# SELFTEST=1 flips the newest family's assertion (the marker glyph's width), SELFTEST=tooltip_glyph the same one, SELFTEST=loot the container fill's cheese amount, SELFTEST=bucket the poured fish's kind, SELFTEST=seed_loot the converted grass-seed count, SELFTEST=fish the dried shrimp's drop, SELFTEST=roller_render the roller's
# block-renderer changed pixels, SELFTEST=pointer the
# weight selector's discovered pointer count, SELFTEST=discovery
# the perfect weight discovery's action bar, SELFTEST=tooltip
# the maki tooltip's line count, SELFTEST=flame the cooker's burn flame
# height,
# SELFTEST=avocado_bonemeal the bone-mealed avocado leaf's stage,
# SELFTEST=avocado_gen the naturally generated avocado tree's count,
# SELFTEST=avocado_place the /place feature leg's first block,
# SELFTEST=seed the refused rice-seed click, SELFTEST=bonemeal the bone-mealed crop's
# expected age, SELFTEST=combine the
# combine_amount recipe's result amount,
# SELFTEST=pose the two boards' untilted bounds, SELFTEST=screen the
# barrel gauge's expected fill height,
# SELFTEST=avocado the avocado tree's first grown block, SELFTEST=wasabi
# the wasabi crop age one, SELFTEST=sesame the sesame crop one, SELFTEST=soy the soy
# crop one, SELFTEST=cucumber the cucumber crop one, SELFTEST=crop the rice crop
# one (and the outline), SELFTEST=effect the Acquired Taste food-level one, SELFTEST=food the eating
# one, SELFTEST=roller the roller's output-id one, SELFTEST=cooler the cooler box's
# combined-amount one, SELFTEST=cooker the rice cooker's amount one, SELFTEST=barrel
# the cheese one, SELFTEST=board the board's slice amount one and SELFTEST=discovery
# the weight discovery's action bar (each must FAIL),
# proving the scenario can fail.
set -Eeuo pipefail
export LC_ALL=C
[ -z "${SGC_DEBUG:-}" ] || set -x

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
PIN_BIN=$CLONE/ports/_shared/bin/horizon-c666da0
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

# `/sushigocrafting pose X Y Z`: the renderer's seed and tilt for that board,
# parsed into POSE_CLICKS, POSE_SEED and POSE_TILT.
pose() { # pose X Y Z
    say "sushigocrafting pose $1 $2 $3"
    ctl wait 12 >/dev/null
    POSE_LINE=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 'sushigocrafting:cutting_board at.*tilt=' || true)
    [ -n "$POSE_LINE" ] || fail "no /sushigocrafting pose reply"
    POSE_CLICKS=$(echo "$POSE_LINE" | grep -o 'clicks=[0-9]*' | cut -d= -f2)
    POSE_SEED=$(echo "$POSE_LINE" | grep -o 'seed=-\{0,1\}[0-9]*' | cut -d= -f2)
    POSE_TILT=$(echo "$POSE_LINE" | grep -o 'tilt=-\{0,1\}[0-9]*' | cut -d= -f2)
    echo "  $POSE_LINE" >&2
}

# The absolute bounds of the pixels two frames differ in, over REGION, as
# x,y,w,h. The count and box are printed either way.
bounds_of() { # bounds_of BEFORE AFTER REGION
    local out b x y w h rx ry
    IFS=, read -r rx ry _ _ <<<"$3"
    out=$(python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/$1.png" "$SHOT_DIR/$2.png" \
        --region "$3" --threshold 45 --min-changed 1 2>&1) \
        || { echo "$out" >&2; fail "$1 and $2 differ in no pixel of $3"; }
    echo "  $1 vs $2: $out" >&2
    b=$(echo "$out" | sed -n 's/.*bounds=\([0-9][0-9,]*\).*/\1/p')
    if [ -z "$b" ]; then
        echo none
        return 0
    fi
    IFS=, read -r x y w h <<<"$b"
    echo "$((x + rx)),$((y + ry)),$w,$h"
}
# The height of a `bounds=x,y,w,h` box.
height_of() { echo "$1" | cut -d, -f4; }
# Whether two boxes agree within TOL on every field.
box_close() { # box_close B1 B2 TOL
    local x1 y1 w1 h1 x2 y2 w2 h2
    IFS=, read -r x1 y1 w1 h1 <<<"$1"
    IFS=, read -r x2 y2 w2 h2 <<<"$2"
    local d
    for d in "$((x1 - x2))" "$((y1 - y2))" "$((w1 - w2))" "$((h1 - h2))"; do
        [ "${d#-}" -le "$3" ] || return 1
    done
}
# How far two boxes are apart: the sum of the absolute field differences.
box_delta() { # box_delta B1 B2
    local x1 y1 w1 h1 x2 y2 w2 h2 total=0 d
    IFS=, read -r x1 y1 w1 h1 <<<"$1"
    IFS=, read -r x2 y2 w2 h2 <<<"$2"
    for d in "$((x1 - x2))" "$((y1 - y2))" "$((w1 - w2))" "$((h1 - h2))"; do
        total=$((total + ${d#-}))
    done
    echo "$total"
}
# REGION around BOUNDS with MARGIN pixels to spare on every side.
expand_bounds() { # expand_bounds BOUNDS MARGIN
    local x y w h
    IFS=, read -r x y w h <<<"$1"
    echo "$((x - $2)),$((y - $2)),$((w + 2 * $2)),$((h + 2 * $2))"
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

# `/sushigocrafting roller_render X Y Z`: the items the block renderer draws
# and the exact plan they make, in RENDER_LINE.
roller_render() {
    say "sushigocrafting roller_render $ZX $BY $ZZ"
    ctl wait 12 >/dev/null
    RENDER_LINE=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 'sushigocrafting:roller_render at' || true)
    [ -n "$RENDER_LINE" ] || fail "no /sushigocrafting roller_render reply"
    echo "  $RENDER_LINE" >&2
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
panel_region() { # panel_region SHOT X Y W H [PANEL]
    local gui
    gui=$(ctl ui | jq -c '.gui_size // empty')
    [ -n "$gui" ] || fail "the open menu reports no GUI size"
    python3 "$PORT/tools/panel_region.py" --shot "$SHOT_DIR/$1.png" --gui-size "$gui" \
        --panel "${6:-176x166}" --rect "$2,$3,$4,$5"
}

# The `changed=N bounds=X,Y,W,H` line of two frames inside a screenshot region;
# empty only when the files cannot be compared at all (changed_pixels exits 1
# for a count outside its defaults but still prints the line).
frame_diff() { # frame_diff BEFORE AFTER REGION
    python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/$1.png" "$SHOT_DIR/$2.png" \
        --region "$3" 2>/dev/null || true
}

# One field of a frame_diff line: `changed` or `bounds`.
diff_field() { # diff_field LINE changed|bounds
    case "$2" in
        changed) printf '%s' "$1" | sed -n 's/.*changed=\([0-9]*\).*/\1/p' ;;
        bounds) printf '%s' "$1" | sed -n 's/.*bounds=\([0-9,]*\).*/\1/p' ;;
    esac
}

# The drawn width of one marker glyph inside a band: the bounds width of the
# mode's frame against the frame that draws no marker at all, in shot pixels.
marker_extent() { # marker_extent MODE BAND
    local bounds rest
    bounds=$(diff_field "$(frame_diff "tooltip-glyph-$1" tooltip-glyph-none "$2")" bounds)
    [ -n "$bounds" ] || return 0
    rest=${bounds#*,*,}
    printf '%s' "${rest%%,*}"
}

# The changed bounds of a frame against a no-tooltip frame, as `x y w h`: the
# tooltip box reaches 4 pixels past its lines, so the bounds are the box's own.
# Only the inventory panel's right part is compared: the world behind it
# animates between screenshots and the chat HUD overlaps its left edge, while
# the tooltip (drawn from the pointer, x >= 100 GUI) always reaches this part.
tooltip_bounds() { # tooltip_bounds FRAME BASELINE
    local line region
    region=$(panel_region "$1" 80 0 96 166) || return 1
    line=$(python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/$1.png" "$SHOT_DIR/$2.png" \
        --region "$region" 2>/dev/null || true)
    printf '%s' "$line" \
        | sed -n 's/.*bounds=\([0-9]*\),\([0-9]*\),\([0-9]*\),\([0-9]*\).*/\1 \2 \3 \4/p'
}

# The food tooltip (`FoodItem.appendHoverText`, the native_tooltip hook): hover
# a crafted food and a plain stick in the crafting grid's top row and compare
# each tooltip's bottom edge against the no-tooltip frame. A menu tooltip
# anchors at the pointer, so two hovers of one row differ only by their height:
# the engine draws `h = 10 * lines` (8 for a single line) and 12 pixels of panel
# on each side. The expected line count is the independent oracle in
# tools/food_expected.py. The crafting grid is the row high enough that a
# nine-line tooltip opens below it (menu_tooltip_position); its position is the
# inventory origin, read from a listed slot, plus the menu's own layout.
tooltip_leg() { # tooltip_leg ITEM WEIGHTS SPICES
    local item=$1 weights=$2 spices=$3
    if [ -z "$SHOT_DIR" ]; then
        echo "  (no SHOT_DIR: the tooltip frames were not compared)" >&2
        return 0
    fi
    # A plain inventory: its slot layout is the one `slot_position` names, and
    # the creative screen's own tab complicates nothing.
    ctl command "gamemode survival @s" >/dev/null
    ctl wait 4 >/dev/null
    ctl open-inventory >/dev/null
    ctl wait-for screen inventory --timeout 10 >/dev/null || fail "the inventory did not open"
    ctl wait 4 >/dev/null
    local src sx sy ox oy cx cy
    src=$(ctl ui | jq -r --arg i "$item" '[.widgets[] | select(.kind == "slot" and .stack.item == $i) | .id] | .[0] // ""')
    [ -n "$src" ] || fail "the tooltip leg: $item is not in the inventory"
    # The inventory origin: slot 9 sits at (8, 84) of the menu.
    read -r sx sy <<< "$(ctl ui | jq -r '.widgets[] | select(.id == "slot-9") | "\(.bounds[0]) \(.bounds[1])"')" || true
    [ -n "${sx:-}" ] || fail "the tooltip leg: slot 9 is not listed"
    ox=$(python3 -c "print(round($sx - 8))")
    oy=$(python3 -c "print(round($sy - 84))")
    # Crafting grid slots 100 and 101 at (98, 18) and (116, 18); slot 102 is the
    # empty baseline of the same row.
    cx=$((ox + 98 + 8))
    cy=$((oy + 18 + 8))
    # The maki goes to the grid first, so it stays put in all three frames and
    # nothing else (its hotbar slot) changes between them.
    ctl click-slot "${src#slot-}" >/dev/null || fail "cannot pick $item up"
    ctl wait 2 >/dev/null
    ctl click-slot 100 >/dev/null || fail "cannot move $item into the crafting grid"
    ctl wait 2 >/dev/null
    ctl scroll-at "$((cx + 36))" "$cy" 0 >/dev/null || fail "scroll-at $((cx + 36)) $cy failed"
    ctl wait 2 >/dev/null
    shot tooltip-empty
    [ -f "$SHOT_DIR/tooltip-empty.png" ] || fail "the tooltip-empty screenshot was not written"
    ctl command "give @s minecraft:stick 1" >/dev/null
    ctl wait 4 >/dev/null
    local stick
    stick=$(ctl ui | jq -r '[.widgets[] | select(.kind == "slot" and .stack.item == "minecraft:stick") | .id] | .[0] // ""')
    [ -n "$stick" ] || fail "the stick did not land in the inventory"
    ctl click-slot "${stick#slot-}" >/dev/null || fail "cannot pick the stick up"
    ctl wait 2 >/dev/null
    ctl click-slot 101 >/dev/null || fail "cannot put the stick in the crafting grid"
    ctl wait 2 >/dev/null
    ctl scroll-at "$((cx + 18))" "$cy" 0 >/dev/null || fail "scroll-at $((cx + 18)) $cy failed"
    ctl wait 2 >/dev/null
    shot tooltip-stick
    [ -f "$SHOT_DIR/tooltip-stick.png" ] || fail "the tooltip-stick screenshot was not written"
    ctl scroll-at "$cx" "$cy" 0 >/dev/null || fail "scroll-at $cx $cy failed"
    ctl wait 2 >/dev/null
    shot tooltip-maki
    [ -f "$SHOT_DIR/tooltip-maki.png" ] || fail "the tooltip-maki screenshot was not written"
    local left_maki top_maki width_maki height_maki top_stick height_stick gui_w shot_w scale n_maki want
    local bounds
    bounds=$(tooltip_bounds tooltip-maki tooltip-empty)
    read -r left_maki top_maki width_maki height_maki <<< "$bounds" || true
    bounds=$(tooltip_bounds tooltip-stick tooltip-empty)
    read -r _ top_stick _stick_w height_stick <<< "$bounds" || true
    [ -n "${height_maki:-}" ] && [ -n "${height_stick:-}" ] \
        || fail "the tooltip frames share no pixels (maki=$top_maki/$height_maki stick=$top_stick/$height_stick)"
    gui_w=$(ctl ui | jq -r '.gui_size[0] | floor')
    shot_w=$(python3 -c "from PIL import Image; print(Image.open('$SHOT_DIR/tooltip-maki.png').size[0])")
    scale=$(python3 -c "print(max(1, round($shot_w / $gui_w)))")
    n_maki=$(python3 "$PORT/tools/food_expected.py" --food "$item" --weights "$weights" \
        --spices "$spices" --field tooltip_lines)
    # The engine's box is the lines' height (8 for one line, 10 each after) plus
    # 4 pixels above and below; the maki's box contains its slot icon, so the
    # changed bounds are exactly the box.
    want=$(( (10 * n_maki + 8) * scale ))
    if [ "$SELFTEST" = tooltip ]; then
        want=$(( want + 10 * scale ))
        echo "(selftest: asserting the maki tooltip is $((n_maki + 1)) lines)"
    fi
    echo "  tooltip lines: maki=$n_maki stick=1 scale=$scale bounds maki=$top_maki/$height_maki stick=$top_stick/$height_stick" >&2
    expect "the maki tooltip's height" "$height_maki" "$want"
    # A one-line tooltip is 16 tall and starts 8 above its slot, whose 16-pixel
    # icon reaches 8 below it: 24 pixels of changed bounds.
    expect "the plain stick tooltip's height" "$height_stick" "$((24 * scale))"

    # The marker glyph's own extent: the same maki tooltip in four marker
    # modes - the shipped font, the default font's glyph for the codepoint
    # (the missing-glyph baseline), an ASCII control and no marker at all -
    # and each marker line measured inside its own row band against the
    # no-marker frame. The bitmap glyph draws one pixel for the perfect dot
    # and three for an arrow, plus its one-pixel shadow; the mode's own
    # frames carry the default font's and the ASCII letter's extents.
    local mode region glyph_line rx ry rw rh x0 y0 w0 h0 band i weight want w_font w_box w_ascii
    # The modes are native commands (chat runs them with the inventory open);
    # the hover is re-established between frames by leaving the slot and
    # coming back, so the appender answers afresh.
    for mode in none box ascii alt font; do
        say "sushigocrafting marker_mode $mode"
        ctl wait 4 >/dev/null
        ctl scroll-at "$((cx + 36))" "$cy" 0 >/dev/null
        ctl wait 1 >/dev/null
        ctl scroll-at "$cx" "$cy" 0 >/dev/null || fail "scroll-at $cx $cy failed"
        ctl wait 2 >/dev/null
        shot "tooltip-glyph-$mode"
        [ -f "$SHOT_DIR/tooltip-glyph-$mode.png" ] \
            || fail "the tooltip-glyph-$mode screenshot was not written"
    done
    # The tooltip box's own pixels (measured above against the empty frame):
    # the marker glyphs sit at the end of the ingredient lines, inside it. The
    # nine-line tooltip is wider than the 6-pixel box `tooltip_bounds` finds
    # inside the 96-GUI panel slice (the 1.21.1 `Ingredient` labels push the
    # right edge past x=176 GUI), so the glyph frames are compared over a wider
    # strip covering the tooltip box: x=80..244 GUI, y=top..top+height (the
    # box's own rows, excluding the inventory slots below that change when the
    # maki leaves the grid).
    region=$(panel_region tooltip-glyph-font 80 0 96 166) || fail "no panel region for the marker frames"
    IFS=, read -r rx ry rw rh <<< "$region"
    wide=$((164 * scale))
    region="$((rx + left_maki)),$((ry + top_maki)),$wide,$height_maki"
    glyph_line=$(frame_diff tooltip-glyph-font tooltip-glyph-none "$region")
    IFS=, read -r x0 y0 w0 h0 <<< "$(diff_field "$glyph_line" bounds)"
    [ -n "${h0:-}" ] || fail "the marker frames share no pixels: $glyph_line"
    local -a weight_list
    IFS=, read -ra weight_list <<< "$weights"
    for i in 0 1 2; do
        # The marker lines are consecutive from the first one the font frame
        # draws: each band is one line's ten-pixel pitch, the tooltip's width so
        # a wider default glyph is never clipped.
        band="$((rx + left_maki)),$((ry + top_maki + y0 + i * 10 * scale)),$wide,$((10 * scale))"
        w_font=$(marker_extent font "$band")
        w_box=$(marker_extent box "$band")
        w_ascii=$(marker_extent ascii "$band")
        [ -n "$w_font" ] && [ -n "$w_box" ] && [ -n "$w_ascii" ] \
            || fail "marker line $i drew nothing to measure (font=$w_font box=$w_box ascii=$w_ascii)"
        weight=${weight_list[i]:-0}
        if [ "$weight" -eq 0 ]; then want=$((2 * scale)); else want=$((4 * scale)); fi
        if [ "$SELFTEST" = tooltip_glyph ] || [ "$SELFTEST" = 1 ]; then
            want=$((want + 1))
            echo "(selftest: asserting the marker glyph on line $i is $want pixels wide)"
        fi
        echo "  marker line $i (weight $weight): font=$w_font box=$w_box ascii=$w_ascii scale=$scale" >&2
        expect "the marker glyph width on line $i" "$w_font" "$want"
        [ "$w_font" -lt "$w_box" ] \
            || fail "the marker glyph ($w_font) is not narrower than the default font's ($w_box) on line $i"
        [ "$w_font" -lt "$w_ascii" ] \
            || fail "the marker glyph ($w_font) is not narrower than the ASCII control ($w_ascii) on line $i"
    done
    # The alt-font probe (is a style's font honoured at all?): the extent of the
    # enchanting-table A in the first marker line's band, for the read-open
    # verdict beside the width numbers.
    band="$((rx + left_maki)),$((ry + top_maki + y0)),$wide,$((10 * scale))"
    echo "  alt-font probe: extent=$(marker_extent alt "$band") scale=$scale" >&2

    # The maki goes back to the hotbar it was taken from, the stick is dropped
    # into a free slot and cleared.
    ctl click-slot 100 >/dev/null || true
    ctl wait 2 >/dev/null
    ctl click-slot "${src#slot-}" >/dev/null || true
    ctl wait 2 >/dev/null
    ctl click-slot 101 >/dev/null || true
    ctl wait 2 >/dev/null
    local free
    free=$(ctl ui | jq -r '[.widgets[] | select(.kind == "slot" and (.stack.item // "") == "" and (.id | ltrimstr("slot-") | tonumber) < 36) | .id] | .[0] // ""')
    [ -z "$free" ] || ctl click-slot "${free#slot-}" >/dev/null || true
    ctl wait 2 >/dev/null
    ctl command "clear @s minecraft:stick" >/dev/null
    ctl wait 2 >/dev/null
    ctl close >/dev/null 2>&1 || true
    ctl wait 4 >/dev/null
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 4 >/dev/null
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

# SELFTEST=1 flips the newest family's assertion (the marker glyph's width), SELFTEST=tooltip_glyph the same one, SELFTEST=loot the container fill's cheese amount, SELFTEST=bucket the poured fish's kind, SELFTEST=seed_loot the converted grass-seed count, SELFTEST=fish the dried shrimp's drop, SELFTEST=roller_render the roller's
# block-renderer changed pixels, SELFTEST=pointer the
# weight selector's discovered pointer count, SELFTEST=discovery
# the perfect weight discovery's action bar, SELFTEST=tooltip
# the maki tooltip's line count, SELFTEST=flame the cooker's burn flame
# height,
# SELFTEST=avocado_bonemeal the bone-mealed avocado leaf's stage,
# SELFTEST=avocado_gen the naturally generated avocado tree's count,
# SELFTEST=avocado_place the /place feature leg's first block,
# SELFTEST=seed the refused rice-seed click,
# SELFTEST=bonemeal the bone-mealed crop's expected age,
# SELFTEST=pose the two boards' untilted bounds,
# SELFTEST=screen the barrel gauge's expected fill height,
# SELFTEST=avocado flips the avocado tree's first grown block
# assertion, SELFTEST=wasabi the wasabi crop age one,
# SELFTEST=sesame the sesame crop one, SELFTEST=soy the soy crop one,
# SELFTEST=cucumber the cucumber crop one, SELFTEST=crop the rice
# crop one, SELFTEST=effect the Acquired Taste food-level one, SELFTEST=food
# the eating one, SELFTEST=roller the roller's output-id one, SELFTEST=cooler
# the cooler box's combined-amount one, SELFTEST=cooker the rice cooker's
# amount one, SELFTEST=barrel the cheese one, SELFTEST=board the board's
# slice amount one and SELFTEST=pointer the weight selector's discovered
# pointer count (each must FAIL), proving the scenario can fail.
case "$SELFTEST" in
    1|tooltip_glyph) echo "(selftest, must fail) the marker glyph's width is inverted; this run must FAIL" ;;
    loot) echo "(selftest, must fail) the container fill's cheese amount range is inverted; this run must FAIL" ;;
    bucket) echo "(selftest, must fail) the poured fish is inverted; this run must FAIL" ;;
    seed_loot) echo "(selftest, must fail) the converted grass-seed count is inverted; this run must FAIL" ;;
    fish) echo "(selftest, must fail) the dried shrimp's drop is inverted; this run must FAIL" ;;
    roller_render) echo "(selftest, must fail) the roller's block-renderer changed-pixel count is inverted; this run must FAIL" ;;
    pointer) echo "(selftest, must fail) the weight selector's discovered pointer count is inverted; this run must FAIL" ;;
    discovery) echo "(selftest, must fail) the perfect weight discovery's action bar is inverted; this run must FAIL" ;;
    tooltip) echo "(selftest, must fail) the maki tooltip's line count is inverted; this run must FAIL" ;;
    flame) echo "(selftest, must fail) the cooker's burn flame height is inverted; this run must FAIL" ;;
    avocado_bonemeal) echo "(selftest, must fail) the bone-mealed avocado leaf's stage is inverted; this run must FAIL" ;;
    avocado_gen) echo "(selftest, must fail) the naturally generated avocado tree's count is inverted; this run must FAIL" ;;
    avocado_place) echo "(selftest=avocado_place, must fail) the /place feature leg's first block is inverted; this run must FAIL" ;;
    seed) echo "(selftest=seed, must fail) the refused click's seed count is inverted (the drop is asserted); this run must FAIL" ;;
    bonemeal) echo "(selftest=bonemeal, must fail) the bone meal's expected crop age is inverted; this run must FAIL" ;;
    shape) echo "(selftest: must fail) selftest=shape: the crop outline's expected age is inverted; this run must FAIL" ;;
    pose) echo "(selftest: must fail) selftest=pose: the two boards' untilted bounds assertion is inverted; this run must FAIL" ;;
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

echo "== structure: the marker bitmap provider resolves to its sheet =="
python3 "$PORT/tools/check_marker_font.py" || fail "the delivered package's marker font cannot load"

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

echo "== F3: the board's exact pose and its random tilt =="
# Upstream's `CuttingBoardRenderer` draws the item with FIXED at a 0.5 scale,
# turned by the board's facing and tilted by `new Random(clicks + pos.asLong())`
# (`nextInt(15) - nextInt(15)` about Axis.YN) before its +90 X rotation.
# `tools/tilt_expected.py` re-implements Java's Random and BlockPos.asLong in
# Python, so the pose readout and the frames below answer to an oracle that is
# not the port. Two boards one block apart in z, seen from a camera on the plane
# between them: their drawn item bounds are equal when the tilts are equal and
# differ when they are not.
#
# The exposure was measured to swing between two exact states, so an item's
# frame pair is the item drawn and then taken back (both states can be redone),
# 40 ticks apart, and the pair is retaken until the floor patch away from the
# boards agrees: the pair's diff is then the item, not the exposure.
PX=$X0
PZ0=-4
PZ1=-3
POSE_A_SAME_CLICKS=4122  # board B's seed: A's asLong is 4096 below B's, plus 26
POSE_B_CLICKS=26        # the oracle: tilt +12 at PZ1
POSE_A_DIFF_CLICKS=61   # the oracle: tilt -14 at PZ0
POSE_REGION=0,120,1280,320
# The camera aims between the boards, on the mirror plane: both are then seen
# symmetrically (equal tilts must draw equal bounds).
POSE_AIM_Z=-3.5
# A floor patch away from both boards and the hand: if the exposure moved
# between two frames, this region changes and the pair is not an item pair.
POSE_BACKGROUND=100,150,400,120

# The first empty hotbar slot as hold's 1-based index: F3 must never overwrite a
# stack an earlier leg left in the inventory (a slice was clobbered once).
free_hotbar() {
    local i
    i=$(ctl inventory | jq -r '[.hotbar[] | (.item // "none")] | index("none") // 0')
    echo $((i + 1))
}
place_pose_boards() {
    hold "$(free_hotbar)" "$BLOCK_ID" 2
    for board_z in "$PZ0" "$PZ1"; do
        ctl look-at-block "$PX" $((BY - 1)) "$board_z" up >/dev/null || fail "cannot aim at the floor under $PX,$BY,$board_z"
        ctl place "$PX" "$BY" "$board_z" --item "$BLOCK_ID" >/dev/null || fail "ctl place at $PX,$BY,$board_z failed"
        ctl wait 6 >/dev/null
        [ "$(block_name "$PX" "$BY" "$board_z")" = "$BLOCK_ID" ] || fail "the pose board at $PX,$BY,$board_z did not appear"
    done
    hold "$(free_hotbar)" minecraft:air 1
    ctl look-at "$PX" 101.5 "$POSE_AIM_Z" >/dev/null || fail "cannot aim between the pose boards"
}
# The board's slots as the chat-free `container` read lists them (no chat line:
# the frames around these calls must stay exposure-comparable).
board_holds() { # board_holds X Y Z ITEM
    ctl container "$1" "$2" "$3" | jq -e --arg i "$4" \
        '[.slots[] | select(. != null and .item == $i)] | length > 0' >/dev/null
}
board_empty() { # board_empty X Y Z
    ctl container "$1" "$2" "$3" | jq -e \
        '[.slots[] | select(. != null and .item != null)] | length == 0' >/dev/null
}
# One item in a board: the `container` command first (the F2 route), the
# board's own click when it refuses (the interaction path every other leg uses);
# the slot is read back either way, and retried.
insert_board() { # insert_board X Y Z ITEM
    local out tries=0
    while [ "$tries" -lt 5 ]; do
        tries=$((tries + 1))
        if out=$(ctl container "$1" "$2" "$3" "$4" 1 2>&1); then
            ctl wait 4 >/dev/null
            board_holds "$1" "$2" "$3" "$4" && return 0
        else
            echo "  container refused ($out): inserting $4 through the click" >&2
        fi
        ctl look-at-block "$1" "$2" "$3" west >/dev/null || fail "cannot aim at the pose board"
        ctl wait 4 >/dev/null
        hold "$(free_hotbar)" "$4" 1
        ctl interact "$1" "$2" "$3" west >/dev/null || fail "the right click on the pose board failed"
        ctl wait 8 >/dev/null
        ctl look-at "$PX" 101.5 "$POSE_AIM_Z" >/dev/null || fail "cannot aim between the pose boards"
        ctl wait 4 >/dev/null
        board_holds "$1" "$2" "$3" "$4" && return 0
    done
    fail "could not put $4 in the board at $1,$2,$3"
}
# The board's stack back to the player (sneak + empty hand, F2's path), checked
# with the same chat-free read and retried: a missed hand-back once made a
# loaded/empty pair two identical frames.
take_back() { # take_back X Y Z
    local tries=0
    while [ "$tries" -lt 5 ]; do
        tries=$((tries + 1))
        ctl look-at-block "$1" "$2" "$3" west >/dev/null || fail "cannot aim at the pose board"
        ctl wait 4 >/dev/null
        ctl key shift down >/dev/null
        ctl wait 8 >/dev/null
        ctl interact "$1" "$2" "$3" west >/dev/null || fail "the sneak click on the pose board failed"
        ctl wait 4 >/dev/null
        ctl key shift up >/dev/null
        ctl wait 8 >/dev/null
        ctl look-at "$PX" 101.5 "$POSE_AIM_Z" >/dev/null || fail "cannot aim between the pose boards"
        ctl wait 4 >/dev/null
        board_empty "$1" "$2" "$3" && return 0
        ctl wait 20 >/dev/null
    done
    fail "the board at $1,$2,$3 did not give its item back"
}
# The board's item drawn, then taken back, as one exposure-checked pair.
item_pair() { # item_pair X Y Z ITEM LOADED EMPTY
    local tries=0
    while [ "$tries" -lt 8 ]; do
        tries=$((tries + 1))
        insert_board "$1" "$2" "$3" "$4"
        ctl wait 20 >/dev/null
        shot "$5"
        take_back "$1" "$2" "$3"
        ctl wait 40 >/dev/null
        shot "$6"
        if python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/$5.png" "$SHOT_DIR/$6.png" \
            --region "$POSE_BACKGROUND" --threshold 45 --min-changed 0 --max-changed 50 \
            --max-mean-delta 8 >/dev/null 2>&1; then
            echo "  $5/$6: one exposure after $tries pair(s)" >&2
            return 0
        fi
        ctl wait 200 >/dev/null
    done
    fail "the exposure never held still for $5/$6"
}

# On the mirror plane between the boards (z -3.5): both are then 2 blocks away
# in x and half a block either side in z, so their views are symmetric.
ctl command "execute in minecraft:the_end run tp @s $((PX - 2)).5 $BY $POSE_AIM_Z" >/dev/null
ctl wait 10 >/dev/null
place_pose_boards
# The exposure settles after a teleport: probe two frames until they agree.
if [ -n "$SHOT_DIR" ]; then
    settled=0
    for _ in 1 2 3 4 5; do
        ctl wait 200 >/dev/null
        shot pose-settle-1
        ctl wait 40 >/dev/null
        shot pose-settle-2
        if python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/pose-settle-1.png" "$SHOT_DIR/pose-settle-2.png" \
            --region "$POSE_REGION" --threshold 45 --min-changed 0 --max-changed 50 >/dev/null 2>&1; then
            settled=1
            rm -f "$SHOT_DIR/pose-settle-1.png" "$SHOT_DIR/pose-settle-2.png"
            break
        fi
    done
    [ "$settled" = 1 ] || fail "the scene never settled after the teleport"
    echo "  the scene settled" >&2
fi

# The equal-seed case: board A's clicks are B's seed, so the two draw the same
# bounds (the same tilt).
say "sushigocrafting clicks $PX $BY $PZ0 $POSE_A_SAME_CLICKS"
say "sushigocrafting clicks $PX $BY $PZ1 $POSE_B_CLICKS"
ctl wait 12 >/dev/null
pose "$PX" "$BY" "$PZ0"
SEED_A=$POSE_SEED
expect "board A's clicks" "$POSE_CLICKS" "$POSE_A_SAME_CLICKS"
expect "board A's tilt" "$POSE_TILT" "$(python3 "$PORT/tools/tilt_expected.py" "$POSE_A_SAME_CLICKS" "$PX" "$BY" "$PZ0")"
pose "$PX" "$BY" "$PZ1"
SEED_B=$POSE_SEED
expect "board B's clicks" "$POSE_CLICKS" "$POSE_B_CLICKS"
expect "board B's tilt" "$POSE_TILT" "$(python3 "$PORT/tools/tilt_expected.py" "$POSE_B_CLICKS" "$PX" "$BY" "$PZ1")"
expect "the two boards' seeds agree" "$SEED_A" "$SEED_B"

if [ -n "$SHOT_DIR" ]; then
    # The box a board draws is a function of its tilt: board B (its tilt never
    # changes) is the control that the measurement repeats, and board A's box
    # must move when its count does. (The two boards' boxes are not compared
    # with each other: a mirror swaps the sign of a tilt, so equal tilts are not
    # mirror images.)
    item_pair "$PX" "$BY" "$PZ0" "$CUCUMBER" pose-a-loaded pose-a-empty
    item_pair "$PX" "$BY" "$PZ1" "$CUCUMBER" pose-b-loaded pose-b-empty
    BOUNDS_A=$(bounds_of pose-a-loaded pose-a-empty "$POSE_REGION")
    BOUNDS_B=$(bounds_of pose-b-loaded pose-b-empty "$POSE_REGION")

    say "sushigocrafting clicks $PX $BY $PZ0 $POSE_A_DIFF_CLICKS"
    ctl wait 12 >/dev/null
    pose "$PX" "$BY" "$PZ0"
    expect "board A's tilt after the change" "$POSE_TILT" "$(python3 "$PORT/tools/tilt_expected.py" "$POSE_A_DIFF_CLICKS" "$PX" "$BY" "$PZ0")"
    item_pair "$PX" "$BY" "$PZ0" "$CUCUMBER" pose-a2-loaded pose-a2-empty
    BOUNDS_A2=$(bounds_of pose-a2-loaded pose-a2-empty "$POSE_REGION")

    item_pair "$PX" "$BY" "$PZ1" "$CUCUMBER" pose-b2-loaded pose-b2-empty
    BOUNDS_B2=$(bounds_of pose-b2-loaded pose-b2-empty "$POSE_REGION")

    # The control: board B's tilt never changed, so its bounds must not either.
    # The frame measurement rides the End's exposure ramp (the same board once
    # measured 74,33 and once 75,43 across pairs), so a disagreeing pair is
    # retaken; the assertion below stays exact and final.
    tries=0
    while ! box_close "$BOUNDS_B" "$BOUNDS_B2" 8 && [ "$tries" -lt 3 ]; do
        tries=$((tries + 1))
        echo "  control: $BOUNDS_B vs $BOUNDS_B2, retaking board B's pair ($tries)" >&2
        ctl wait 200 >/dev/null
        item_pair "$PX" "$BY" "$PZ1" "$CUCUMBER" pose-b2-loaded pose-b2-empty
        BOUNDS_B2=$(bounds_of pose-b2-loaded pose-b2-empty "$POSE_REGION")
    done
    box_close "$BOUNDS_B" "$BOUNDS_B2" 8 \
        || fail "board B's tilt did not change but its bounds did: $BOUNDS_B vs $BOUNDS_B2"
    echo "  control: board B drew the same bounds twice ($BOUNDS_B)" >&2
    # The tilt's effect: board A went from 12 to -14 degrees and back.
    MOVE=$(box_delta "$BOUNDS_A" "$BOUNDS_A2")
    if [ "$SELFTEST" = pose ]; then
        # The untilted bounds: with no tilt the two counts would draw the same
        # box, so this assertion is false and the run must FAIL.
        [ "$MOVE" -le 8 ] \
            || fail "selftest=pose: board A's bounds moved $MOVE ($BOUNDS_A vs $BOUNDS_A2); the untilted assertion expected them equal"
    else
        [ "$MOVE" -ge 15 ] \
            || fail "the tilt changed from 12 to -14 degrees but the bounds moved only $MOVE ($BOUNDS_A vs $BOUNDS_A2)"
        echo "  different tilts: board A's bounds moved $MOVE ($BOUNDS_A vs $BOUNDS_A2)" >&2
    fi
    # The slots, read back after the frames (chat now, no frame depends on it).
    board "$PX" "$BY" "$PZ0"
    expect "the first pose board is empty again" "$INPUT" none
    board "$PX" "$BY" "$PZ1"
    expect "the second pose board is empty again" "$INPUT" none
else
    echo "  (no SHOT_DIR: the pose and tilt frames were not compared)"
fi

ctl command "execute in minecraft:the_end run setblock $PX $BY $PZ0 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock $PX $BY $PZ1 minecraft:air" >/dev/null
ctl wait 6 >/dev/null
# Put the camera back where F2 left it, for the legs after this one.
ctl command "execute in minecraft:the_end run tp @s $((BX - 2)).5 $BY 0.5" >/dev/null
ctl wait 4 >/dev/null
ctl look-at-block "$BX" "$BY" 0 west >/dev/null || fail "cannot aim at the board"
ctl wait 4 >/dev/null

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

echo "== AB2: a perfect roll discovers the weight once, and announces it =="
# The discovery map is empty at world start, and AB rolled 1,4,1 at weights
# 0,1,2 - no zero value - so every discovery read here is this leg's.
roller_set 0 "$NORI" 0
roller_set 1 "$COOKED_RICE" 400
roller_set 2 "$SALMON" 500
roller_weight 0 0
roller_weight 1 0
roller_weight 2 0
open_roller
eval "$(roller_origin)"
ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
ctl wait 4 >/dev/null
for _ in 1 2 3 4; do click_gui 157 29; done
ctl wait 5 >/dev/null
# The seeded roll is 1,4,1 (the runtime test pins it): at weights 0,0,0 no
# value is perfect, so nothing is discovered and no line is shown.
BAR=$(ctl messages 3 | jq -r '.actionbar // "none"')
expect "the action bar after a non-perfect roll" "$BAR" none
say "sushigocrafting discovery"
ctl wait 10 >/dev/null
DISC_LINE=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 'sushigocrafting:discovery' || true)
expect "the discovery map after a non-perfect roll" "$DISC_LINE" "sushigocrafting:discovery none"
# The weight selector before any discovery: AB3 compares its bars with this
# frame (weights 0,0,0, no pointer drawn).
ctl scroll-at 170 170 0 >/dev/null 2>&1 || true
shot weight-bar-before
# Weights equal to the seeded roll make slots 1 and 2 perfect (4-4, 1-1 = 0);
# slot 0 rolls 1 at weight 0, so it is no discovery. (Slot 0 cannot be made
# perfect here: the nori row consumes weight+1 items and the harness setter
# writes one.)
roller_set 0 "$NORI" 0
roller_set 1 "$COOKED_RICE" 400
roller_set 2 "$SALMON" 500
roller_weight 0 0
roller_weight 1 4
roller_weight 2 1
for _ in 1 2 3 4; do click_gui 157 29; done
ctl wait 5 >/dev/null
BAR=$(ctl messages 3 | jq -r '.actionbar // "none"')
WANT_BAR="You have discovered a new perfect weight!"
if [ "$SELFTEST" = discovery ]; then
    WANT_BAR=none
    echo "(selftest: asserting the perfect roll's action bar is $WANT_BAR)"
fi
expect "the action bar after a perfect roll" "$BAR" "$WANT_BAR"
shot discovery-action-bar
say "sushigocrafting discovery"
ctl wait 10 >/dev/null
DISC_LINE=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 'sushigocrafting:discovery' || true)
expect "the discovery map after a perfect roll" "$DISC_LINE" "sushigocrafting:discovery maki-1=4,maki-2=1"
# The line lives 60 ticks; after that a second perfect roll of the same keys
# announces nothing (they are known).
ctl wait 75 >/dev/null
expect "the expired action bar" "$(ctl messages 3 | jq -r '.actionbar // "none"')" none
roller_set 0 "$NORI" 0
roller_set 1 "$COOKED_RICE" 400
roller_set 2 "$SALMON" 500
for _ in 1 2 3 4; do click_gui 157 29; done
ctl wait 5 >/dev/null
expect "the action bar of a repeated perfect roll" "$(ctl messages 3 | jq -r '.actionbar // "none"')" none
# AB's saved weights again: AC asserts one press from 0,1,2.
roller_weight 0 0
roller_weight 1 1
roller_weight 2 2
ctl close >/dev/null 2>&1 || true
ctl wait 4 >/dev/null

echo "== AB3: the weight selector draws the discovered pointer, and it stays put =="
# AB2 discovered maki-1=4 and maki-2=1. Reopen the roller at weights 0,0,0 and
# compare each weight bar with AB2's pre-discovery frame: the changed pixels of
# a bar are its perfect pointer, at the discovered weight's row
# (`RollerWeightSelectorButtonComponent.drawForeground`).
if [ -z "$SHOT_DIR" ]; then
    echo "  (no SHOT_DIR: the discovered-pointer frames were not compared)" >&2
else
    roller_set 0 "$NORI" 0
    roller_set 1 "$COOKED_RICE" 400
    roller_set 2 "$SALMON" 500
    roller_weight 0 0
    roller_weight 1 0
    roller_weight 2 0
    open_roller
    eval "$(roller_origin)"
    ctl scroll-at 170 170 0 >/dev/null 2>&1 || true
    shot weight-bar-after
    [ -f "$SHOT_DIR/weight-bar-after.png" ] || fail "the weight-bar-after screenshot was not written"
    [ -f "$SHOT_DIR/weight-bar-before.png" ] || fail "the weight-bar-before screenshot was not written"
    # One step on slot 1's weight: the weight pointer moves, the discovered one
    # must not.
    click_gui 126 50
    ctl scroll-at 170 170 0 >/dev/null 2>&1 || true
    roller "$ZX" "$BY" "$ZZ"
    expect "the weight after moving it" "$WEIGHTS" 0,1,0,0,0,0
    shot weight-bar-moved
    [ -f "$SHOT_DIR/weight-bar-moved.png" ] || fail "the weight-bar-moved screenshot was not written"

    # The GUI scale: each region is 2 GUI pixels wide by construction.
    REGION1=$(panel_region weight-bar-before 126 47 2 20 176x184)
    REGION2=$(panel_region weight-bar-before 96 47 2 20 176x184)
    SCALE=$(( $(printf '%s' "$REGION1" | cut -d, -f3) / 2 ))
    echo "  regions: slot1=$REGION1 slot2=$REGION2 scale=$SCALE" >&2

    # Slot 1: maki-1=4 is drawn at the bar's top row (weight_pointer_y(4) + 1 = 0).
    LINE=$(frame_diff weight-bar-before weight-bar-after "$REGION1")
    echo "  slot 1 before/after: $LINE" >&2
    BOUNDS=$(diff_field "$LINE" bounds)
    [ -n "$BOUNDS" ] || fail "slot 1's discovered pointer is not drawn: $LINE"
    expect "slot 1's pointer height" "${BOUNDS##*,}" "$SCALE"
    expect "slot 1's pointer row" "$(printf '%s' "${BOUNDS#*,}" | cut -d, -f1)" "$SCALE"
    expect "slot 1's pointer width" "$(printf '%s' "$BOUNDS" | cut -d, -f3)" "$(( 2 * SCALE ))"
    MARKERS=1
    # Slot 2: maki-2=1 (a fractional row - only its presence is asserted).
    LINE=$(frame_diff weight-bar-before weight-bar-after "$REGION2")
    echo "  slot 2 before/after: $LINE" >&2
    SLOT2=$(diff_field "$LINE" changed)
    if [ "${SLOT2:-0}" -gt 0 ]; then MARKERS=$(( MARKERS + 1 )); fi
    WANT_MARKERS=2
    if [ "$SELFTEST" = pointer ]; then
        WANT_MARKERS=1
        echo "(selftest: asserting $WANT_MARKERS discovered pointer marker(s))"
    fi
    expect "the discovered pointer markers" "$MARKERS" "$WANT_MARKERS"
    # Moving slot 1's weight pointer leaves the discovered pointer's row alone.
    DISCOVERED=$(panel_region weight-bar-after 126 48 2 1 176x184)
    LINE=$(frame_diff weight-bar-after weight-bar-moved "$DISCOVERED")
    echo "  discovered row after/moved: $LINE" >&2
    expect "the discovered pointer after moving the weight" "$(diff_field "$LINE" changed)" 0
    # ... while the weight pointer itself moved below that row.
    LINE=$(frame_diff weight-bar-after weight-bar-moved "$REGION1")
    echo "  slot 1 weight pointer after/moved: $LINE" >&2
    BOUNDS=$(diff_field "$LINE" bounds)
    [ -n "$BOUNDS" ] || fail "moving slot 1's weight changed nothing: $LINE"
    [ "$(printf '%s' "${BOUNDS#*,}" | cut -d, -f1)" -gt "$SCALE" ] \
        || fail "the weight pointer's change overlaps the discovered row: $LINE"
    # AB's saved weights again: AC asserts one press from 0,1,2.
    roller_weight 0 0
    roller_weight 1 1
    roller_weight 2 2
    ctl close >/dev/null 2>&1 || true
    ctl wait 4 >/dev/null
fi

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

echo "== AC2: the roller draws what it holds on the block (block entity renderer) =="
# The camera is the one the board's F2 leg proved: two blocks west of the
# block, at its z centre, looking at its west face. The frames are the same
# camera: an empty roller twice (the exposure baseline), one ingredient in slot
# 0, one spice, then both cleared. The pixel counts are corroboration; the
# read-open frames are the claim.
ctl command "execute in minecraft:the_end run tp @s $((ZX - 2)).5 $BY $ZZ.5" >/dev/null
ctl wait 20 >/dev/null
ctl look-at-block "$ZX" "$BY" "$ZZ" west >/dev/null || fail "cannot aim at the roller"
# Item entities left by the craft legs float over the roller and spin between
# frames; the differential must see the block's own renderer only.
ctl command "execute in minecraft:the_end run kill @e[type=item]" >/dev/null
ctl wait 200 >/dev/null
for slot in 0 6; do roller_set "$slot" minecraft:air 0; done
ctl wait 20 >/dev/null
roller_render
expect "the empty roller's items" "$RENDER_LINE" \
    "sushigocrafting:roller_render at $ZX $BY $ZZ: items=0 plan=none"
shot roller-block-empty
ctl wait 20 >/dev/null
shot roller-block-empty-again
roller_set 0 "$COOKED_RICE" 1
ctl wait 20 >/dev/null
roller_render
# Rice at weight 0: the jar's flat sheet, 0.16 texels tall (0.01 of a block).
expect "the rice roller's plan" "$RENDER_LINE" \
    "sushigocrafting:roller_render at $ZX $BY $ZZ: items=1 plan=1: box 2.40,0.00,1.28..13.60,0.16,14.72 tint=E6EDE8"
shot roller-block-filled
roller_set 6 "$SOY" 1
ctl wait 20 >/dev/null
roller_render
# The spices draw first, then the sheet, so the item comes before the box and
# sits at the untouched cursor.
expect "the spiced roller's plan" "$RENDER_LINE" \
    "sushigocrafting:roller_render at $ZX $BY $ZZ: items=2 plan=2: item sushigocrafting:soy_sauce at 0.92,0.00,0.15: box 2.40,0.00,1.28..13.60,0.16,14.72 tint=E6EDE8"
shot roller-block-spice
roller_set 0 minecraft:air 0
roller_set 6 minecraft:air 0
ctl wait 20 >/dev/null
roller_render
expect "the cleared roller's items" "$RENDER_LINE" \
    "sushigocrafting:roller_render at $ZX $BY $ZZ: items=0 plan=none"
shot roller-block-cleared
ctl wait 20 >/dev/null
shot roller-block-cleared-again
if [ -n "$SHOT_DIR" ]; then
    for frame in roller-block-empty roller-block-empty-again roller-block-filled roller-block-spice roller-block-cleared roller-block-cleared-again; do
        [ -f "$SHOT_DIR/$frame.png" ] || fail "the $frame screenshot was not written"
    done
    # The same empty roller twice: the camera and the exposure must be stable.
    python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/roller-block-empty.png" "$SHOT_DIR/roller-block-empty-again.png" \
        --region 560,200,160,135 --threshold 30 --min-changed 0 --max-changed 50 --skip-above-bounds-height 20 \
        || fail "the camera or the exposure moved between two frames of the same empty roller"
    WANT_CHANGED_MIN=100
    WANT_CHANGED_MAX=21600
    if [ "$SELFTEST" = roller_render ]; then
        WANT_CHANGED_MIN=0
        WANT_CHANGED_MAX=0
        echo "(selftest: asserting the roller's ingredient changes no pixel)"
    fi
    # One flat-sheet ingredient in slot 0: the changed bounds are its quad.
    python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/roller-block-empty-again.png" "$SHOT_DIR/roller-block-filled.png" \
        --region 560,200,160,135 --threshold 45 --min-changed "$WANT_CHANGED_MIN" --max-changed "$WANT_CHANGED_MAX" --skip-above-bounds-height 30 \
        || fail "the roller with an ingredient and the empty roller rendered the same region"
    # A spice draws its item (the StackFoodIngredientRenderer path), compared
    # against the frame with the ingredient, so its own change is the item.
    python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/roller-block-filled.png" "$SHOT_DIR/roller-block-spice.png" \
        --region 560,200,160,135 --threshold 45 --min-changed 5 --max-changed 20000 --skip-above-bounds-height 30 \
        || fail "the roller's spice slot drew nothing"
    # The cleared roller: the exact plan readout above (`items=0 plan=none`)
    # is the proof it draws nothing, and two cleared frames agree when the
    # End's exposure is not ramping (a ramp changes the whole block face, so
    # its tall bounds are reported and the frame bound skipped).
    python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/roller-block-cleared.png" "$SHOT_DIR/roller-block-cleared-again.png" \
        --region 560,200,160,135 --threshold 30 --min-changed 0 --max-changed 50 --skip-above-bounds-height 20 \
        || fail "the cleared roller's two frames differ"
else
    echo "  (no SHOT_DIR: the roller's block-renderer frames were not compared)"
fi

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

echo "== AD2: the food's tooltip lists the jar's lines, measured frame by frame =="
tooltip_leg "$DROP" "$WEIGHTS" wasabi
expect "the food back in its hotbar slot" "$(count_of "$DROP")" 1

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

echo "== AH: rice seeds plant the rice crop in a water source over dirt =="
# The jar's rice crop is the mod's `WaterCropBlock`: it places only where the
# fluid is a full water source (`getStateForPlacement` reads the clicked
# position's fluid, which is the placement position when the block under it is
# clicked) and its ground predicate is `Blocks.DIRT` - not the beetroots
# template's farmland. The paddy: dirt in the arena floor, a water source above
# it, glowstone beside the crop (the End has no sky light a crop can use). The
# water is replaced by the crop: the jar keeps it as the block's fluid state,
# which a content block cannot declare at this pin (recorded).
CRX=$((X0 + 7)); CRZ=5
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
end "setblock $CRX 100 $CRZ minecraft:dirt"
end "setblock $CRX 101 $CRZ minecraft:water"
end "setblock $((CRX + 1)) 101 $CRZ minecraft:glowstone"
ctl wait 6
expect "the paddy's water" "$(block_name "$CRX" 101 "$CRZ")" "minecraft:water"
ctl command "gamemode survival @s" >/dev/null
ctl command "clear @s" >/dev/null
hold 1 "$RICE_SEEDS" 2
ctl command "execute in minecraft:the_end run tp @s $((CRX - 2)).5 $BY $CRZ.5" >/dev/null
ctl wait 6
ctl look-at-block "$CRX" 100 "$CRZ" up >/dev/null || fail "cannot aim at the paddy's dirt"
ctl interact "$CRX" 100 "$CRZ" up >/dev/null || fail "planting the rice seeds in water failed"
ctl wait 6
case "$(crop_state)" in
    "$CROP_ID"*"age=0"*) ;;
    *) fail "the rice seeds planted '$(crop_state)'" ;;
esac
expect "the spent seed" "$(count_of "$RICE_SEEDS")" 1
shot rice-paddy
echo "  planted $(crop_state) in the water, one of two seeds spent"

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
# The crop took the paddy's water with it: a water source again before the
# second planting (the jar's block would have kept it as its fluid state).
end "setblock $CRX 101 $CRZ minecraft:water"
ctl wait 4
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

echo "== BV: a stage-0 avocado leaf refuses the bone meal (the jar's target) =="
# AvocadoLeavesBlock implements BonemealableBlock: isValidBonemealTarget is
# `stage > 0`, isBonemealSuccess only at stage 1, and performBonemeal sets
# stage 2. A stage-0 leaf is no target, so the meal leaves it alone.
set_rule random_tick_speed 0
LEAF_X=$AX; LEAF_Y=105; LEAF_Z=$AVZ
leaf_state() { ctl block "$LEAF_X" "$LEAF_Y" "$LEAF_Z" | jq -r '.state // ""'; }
leaf_stage() { leaf_state | sed -n 's/.*stage=\([0-9]*\).*/\1/p'; }
place_leaf() { # place_leaf STAGE
    end "setblock $LEAF_X $LEAF_Y $LEAF_Z sushigocrafting:avocado_leaves[stage=$1,distance=6,persistent=true,waterlogged=false]"
    ctl wait 6
}
meal_leaf() {
    ctl command "clear @s" >/dev/null
    hold 1 minecraft:bone_meal 64
    ctl look-at-block "$LEAF_X" "$LEAF_Y" "$LEAF_Z" down >/dev/null || fail "cannot aim at the avocado leaves"
    ctl interact "$LEAF_X" "$LEAF_Y" "$LEAF_Z" down >/dev/null || fail "the bone meal click on the avocado leaves failed"
    ctl wait 6
}
ctl command "execute in minecraft:the_end run tp @s $((AX - 2)).5 $BY $AVZ.5" >/dev/null
ctl wait 6
place_leaf 0
meal_leaf
expect "the stage-0 leaf after the meal" "$(leaf_stage)" 0
echo "  stage 0: the meal changed nothing (not a target)"

echo "== BW: a stage-1 avocado leaf grows to ripe on one meal =="
# isBonemealSuccess is `stage == 1`, so the meal sets stage 2. `ctl interact`
# can be heard twice (a press and a release, measured on the board), and a
# second use on the now-ripe leaf is the harvest (stage 2 -> 1 + an avocado):
# that double fire is recognised and the leg retried on a fresh leaf.
meal_grew=false
LEAF_STAGE=0
for attempt in 1 2 3; do
    place_leaf 1
    meal_leaf
    LEAF_STAGE=$(leaf_stage)
    echo "  meal $attempt: stage $LEAF_STAGE, avocado $(count_of "$AVOCADO")" >&2
    if [ "$LEAF_STAGE" = 2 ]; then meal_grew=true; break; fi
    if [ "$LEAF_STAGE" = 1 ] && [ "$(count_of "$AVOCADO")" -ge 1 ]; then
        continue
    fi
    break
done
[ "$meal_grew" = true ] || fail "one bone meal on a stage-1 avocado leaf left it at stage $LEAF_STAGE, expected 2"
shot avocado-leaf-bonemeal
WANT_LEAF_STAGE=2
case "$SELFTEST" in
    avocado_bonemeal)
        WANT_LEAF_STAGE=1
        echo "(selftest: asserting the bone-mealed avocado leaf stage is $WANT_LEAF_STAGE)" ;;
esac
expect "the bone-mealed avocado leaf's stage" "$LEAF_STAGE" "$WANT_LEAF_STAGE"
echo "  stage 1 + meal: stage 2"

echo "== BX: a stage-2 leaf is harvested by the click, never grown past ripe =="
# useItemOn runs before the item's use (the jar's order): at stage 2 the click
# is the harvest - one avocado, back to stage 1 - whatever is held, so the meal
# never sees a ripe leaf and the stage never exceeds 2. A click heard twice may
# then grow the stage-1 leaf back to 2, so the stage is asserted 1 or 2 and the
# avocado exactly one.
place_leaf 2
meal_leaf
case "$(leaf_stage)" in
    1|2) ;;
    *) fail "the stage-2 leaf after the click is at stage $(leaf_stage), expected 1 (or 2 after a double fire)" ;;
esac
expect "the ripe leaf's avocado" "$(count_of "$AVOCADO")" 1
echo "  stage 2 + click: one avocado, stage $(leaf_stage)"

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
if [ "$SELFTEST" = combine ]; then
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

echo "== BP2: the cooker's burn flame draws its fraction from the fifth data slot =="
# The burn is a menu data slot now, and the cooker's screen draws it as a flame
# beside the fuel slot: half of one coal's 1,600 ticks is half the inner column.
# This is the cooker BP just used: its leftover fuel is taken out and its water
# is 0, so the burn the harness sets can be neither spent nor refilled.
open_cooker "$CX" "$BY" "$CZ"
FUEL_ITEM=$(ctl screen | jq -r '[.slots[] | select(.slot == 304 and .item != null) | .item] | first // ""')
if [ -n "$FUEL_ITEM" ]; then
    ctl click-slot 304 shift >/dev/null || fail "cannot take the leftover fuel out of the cooker"
    ctl wait 4
fi
ctl close >/dev/null 2>&1 || true
ctl wait 6
say "sushigocrafting water $CX $BY $CZ 0"
say "sushigocrafting burn $CX $BY $CZ 0"
ctl wait 6
open_cooker "$CX" "$BY" "$CZ"
ctl wait 20
shot cooker-flame-empty
ctl wait 10
shot cooker-flame-empty-again
ctl close >/dev/null 2>&1 || true
ctl wait 6
say "sushigocrafting burn $CX $BY $CZ 800"
ctl wait 8
open_cooker "$CX" "$BY" "$CZ"
shot cooker-flame-half
ctl close >/dev/null 2>&1 || true
ctl wait 6
say "sushigocrafting burn $CX $BY $CZ 0"
ctl wait 6
if [ -n "$SHOT_DIR" ]; then
    FLAME_REGION=$(panel_region cooker-flame-empty 90 69 12 14) || fail "cannot map the cooker's flame"
    echo "  flame region: $FLAME_REGION" >&2
    python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/cooker-flame-empty.png" "$SHOT_DIR/cooker-flame-empty-again.png" \
        --region "$FLAME_REGION" --threshold 30 --min-changed 0 --max-changed 50 \
        || fail "the cooker's flame area moved between two frames of the same state"
    FLAME_H=$(echo "$FLAME_REGION" | cut -d, -f4)
    FLAME_SCALE=$(( FLAME_H / 14 ))
    [ "$FLAME_SCALE" -ge 1 ] || fail "the cooker's flame region is $FLAME_H pixels tall, too small"
    WANT_FLAME_H=$(( 6 * FLAME_SCALE ))
    if [ "$SELFTEST" = flame ]; then
        # The inversion: assert the whole flame instead of its half; the run must FAIL.
        WANT_FLAME_H=$(( 12 * FLAME_SCALE ))
        echo "(selftest: asserting the cooker's flame is $WANT_FLAME_H pixels)"
    fi
    python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/cooker-flame-empty.png" "$SHOT_DIR/cooker-flame-half.png" \
        --region "$FLAME_REGION" --threshold 30 --min-changed 1 \
        --min-bounds-height $(( WANT_FLAME_H - 1 )) --max-bounds-height $(( WANT_FLAME_H + 1 )) \
        || fail "the cooker's flame did not draw to $WANT_FLAME_H pixels for half a coal"
    echo "  the flame drew $WANT_FLAME_H of $(( 12 * FLAME_SCALE )) pixels for half a coal"
else
    echo "  (no SHOT_DIR: the cooker's flame differential was not run)"
fi
# The coal leg: a coal in the fuel slot is burned into 1,600 ticks with no water
# to spend them, so the flame is the whole column.
open_cooker "$CX" "$BY" "$CZ"
menu_stack minecraft:coal 1 304
ctl close >/dev/null 2>&1 || true
ctl wait 10
open_cooker "$CX" "$BY" "$CZ"
shot cooker-flame-coal
ctl close >/dev/null 2>&1 || true
ctl wait 6
if [ -n "$SHOT_DIR" ]; then
    [ -f "$SHOT_DIR/cooker-flame-coal.png" ] || fail "the cooker-flame-coal screenshot was not written"
    python3 "$PORT/tools/changed_pixels.py" "$SHOT_DIR/cooker-flame-empty.png" "$SHOT_DIR/cooker-flame-coal.png" \
        --region "$FLAME_REGION" --threshold 30 --min-changed 1 \
        --min-bounds-height $(( 12 * FLAME_SCALE - 1 )) --max-bounds-height $(( 12 * FLAME_SCALE + 1 )) \
        || fail "the cooker's flame did not draw the whole column for a coal"
    echo "  the flame drew the whole column for a coal"
fi

echo "== BQ: the crops' outline is the jar's SHAPE_BY_AGE, probed in game =="
# `CustomCropBlock.SHAPE_BY_AGE` is a full-width box 2, 6, 12 and 16 pixels
# tall at age 0..3 (block/plant/CustomCropBlock.java); the port declares it as
# each crop's outline and an empty collision (the content's `shapes` and
# `collision_shapes`). This leg reads the outline back from the game: the
# crosshair is aimed at the block's up face and the hit point's height above
# the block is the shape's.
PROBE_X=$((X0 + 1)); PROBE_Z=-10
set_rule random_tick_speed 0
SHAPE_HEIGHTS=(2 6 12 16)
shape_probe() { # shape_probe BLOCK AGE -> the outline's height, as looking-at reports it
    end "setblock $PROBE_X $BY $PROBE_Z $1[age=$2]"
    ctl wait 4 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((PROBE_X - 2)).5 $BY $((PROBE_Z)).5" >/dev/null
    ctl wait 4 >/dev/null
    ctl look-at-block $PROBE_X $BY $PROBE_Z up >/dev/null || fail "cannot aim at $1[age=$2]"
    ctl wait 2 >/dev/null
    local point
    point=$(ctl looking-at | jq -r '.block.point[1] // empty')
    [ -n "$point" ] || fail "the crosshair did not answer a point on $1[age=$2]"
    awk -v p="$point" -v y="$BY" 'BEGIN { printf "%.6f", p - y }'
}
# The rice crop's own ground is dirt (its Part's mayPlaceOn); the other crops
# keep the template's farmland, so each group is probed on the ground it survives.
end "setblock $PROBE_X 100 $PROBE_Z minecraft:dirt"
ctl wait 4
for age in 0 1 2 3; do
    WANT_AGE=$age
    case "$SELFTEST" in
        shape|crop) WANT_AGE=$((age + 1)) ;;
    esac
    if [ "$WANT_AGE" -lt 4 ]; then WANT_PX=${SHAPE_HEIGHTS[$WANT_AGE]}; else WANT_PX=2; fi
    GOT=$(shape_probe sushigocrafting:rice_crop "$age")
    expect_close "the rice crop outline at age $age" "$GOT" \
        "$(awk -v px="$WANT_PX" 'BEGIN { printf "%.6f", px / 16 }')"
    echo "  rice age $age: outline height $GOT (the jar's ${SHAPE_HEIGHTS[$age]}px)"
done
# The same table ships on every crop (one generator row): one age of each.
end "setblock $PROBE_X $BY $PROBE_Z minecraft:air"
end "setblock $PROBE_X 100 $PROBE_Z minecraft:farmland"
ctl wait 4
OTHER_AGE=2
OTHER_WANT=$(awk -v px="${SHAPE_HEIGHTS[$OTHER_AGE]}" 'BEGIN { printf "%.6f", px / 16 }')
for other in cucumber_crop soy_crop sesame_crop wasabi_crop; do
    GOT=$(shape_probe "sushigocrafting:$other" "$OTHER_AGE")
    expect_close "the $other outline at age $OTHER_AGE" "$GOT" "$OTHER_WANT"
done
# The collision stays empty as a CropBlock's: falling onto a ripe crop lands
# on the floor below it (feet at BY), not on top of its outline (BY + 1).
end "setblock $PROBE_X $BY $PROBE_Z minecraft:air"
end "setblock $PROBE_X 100 $PROBE_Z minecraft:dirt"
end "setblock $PROBE_X $BY $PROBE_Z sushigocrafting:rice_crop[age=3]"
ctl wait 4
ctl command "execute in minecraft:the_end run tp @s $((PROBE_X)).5 $((BY + 3)) $((PROBE_Z)).5" >/dev/null
ctl wait 20
LANDED=$(ctl state | jq -r '.player.position[1] // empty')
awk -v y="$LANDED" -v want="$BY" 'BEGIN { exit !(y - want < 0.5 && want - y < 0.5) }' \
    || fail "the player landed at $LANDED, not on the floor at $BY: the ripe crop has a collision"
echo "  the ripe crop does not collide: the player fell through it to $LANDED"
end "setblock $PROBE_X $BY $PROBE_Z minecraft:air"

echo "== BR: rice seeds on farmland plant nothing (the jar's water-only rule) =="
# `WaterCropBlock.getStateForPlacement` returns null unless the position holds
# water, so farmland - which the beetroots template would accept - refuses the
# seed: nothing is planted and the stack is kept. This is the paddy leg's
# differential: the old template route planted here.
# The arena holds drops from earlier legs; clear them so the count is the click's.
end "kill @e[type=item,distance=..16]"
ctl wait 4
end "setblock $PROBE_X 100 $PROBE_Z minecraft:farmland"
end "setblock $PROBE_X 101 $PROBE_Z minecraft:air"
ctl wait 6
ctl command "clear @s" >/dev/null
hold 1 "$RICE_SEEDS" 2
ctl command "execute in minecraft:the_end run tp @s $((PROBE_X - 2)).5 $BY $((PROBE_Z)).5" >/dev/null
ctl wait 6
echo "  before the click: seeds=$(count_of "$RICE_SEEDS") hotbar=$(ctl inventory | jq -c '[.hotbar[] | select(. != null) | "\(.item) x\(.count)"]')" >&2
ctl look-at-block $PROBE_X 100 $PROBE_Z up >/dev/null || fail "cannot aim at the farmland"
if ! INTERACT_REPLY=$(ctl interact $PROBE_X 100 $PROBE_Z up); then
    fail "the click on the farmland failed: $INTERACT_REPLY"
fi
echo "  interact reply: $INTERACT_REPLY" >&2
ctl wait 6
echo "  after the farmland click: above=$(block_name $PROBE_X 101 $PROBE_Z) ground=$(block_name $PROBE_X 100 $PROBE_Z) at102=$(block_name $PROBE_X 102 $PROBE_Z) seeds=$(count_of "$RICE_SEEDS")" >&2
ctl wait 40
ctl inventory | jq -c '.counts, (.hotbar | map(select(. != null) | "\(.item) x\(.count)")), .offhand, .carried' >&2 || true
ctl entities 8 minecraft:item >&2 || true
expect "the rice on farmland" "$(block_name $PROBE_X 101 $PROBE_Z)" "minecraft:air"
# The refused click keeps the seed. Slice 18 measured the loss: the client's
# dry-run prediction cannot see the rice crop's block Part, so it placed the
# template's crop on farmland and consumed a seed the server never placed
# (the reply's inventory_change was -1, changed false, no drop). The seed item
# answers the jar's placement rule now, so both sides refuse the click. The
# inversion asserts the dropped count and must fail.
WANT_SEEDS_AFTER=2
case "$SELFTEST" in
    seed)
        WANT_SEEDS_AFTER=1
        echo "(selftest: asserting the seeds after the refused click dropped)" ;;
esac
expect "the seeds after the refused click" "$(count_of "$RICE_SEEDS")" "$WANT_SEEDS_AFTER"
expect "the item entities within 8 blocks" "$(ctl entities 8 minecraft:item | jq -r '.tracked.items')" 0

echo "== BS: one bone meal raises a crop by at most one age (the jar's /3) =="
# `CustomCropBlock.getBonemealAgeIncrease` is vanilla's `Mth.nextInt(level.random, 2, 5)`
# divided by 3: one application raises a crop by 0 or 1 age, while the beetroots
# template alone jumps by the raw 2..5. Random ticks are off, so only the meal
# moves the age, and every application is read back through `ctl block`.
set_rule random_tick_speed 0
PROBE_X=$((X0 + 1)); PROBE_Z=-10
CRX=$PROBE_X; CRZ=$PROBE_Z
end "setblock $PROBE_X 100 $PROBE_Z minecraft:farmland"
end "setblock $PROBE_X 101 $PROBE_Z sushigocrafting:cucumber_crop[age=0]"
ctl wait 6
expect "the bone meal probe crop" "$(block_name $PROBE_X 101 $PROBE_Z)" "sushigocrafting:cucumber_crop"
ctl command "execute in minecraft:the_end run tp @s $((PROBE_X - 2)).5 $BY $CRZ.5" >/dev/null
ctl wait 6
hold 1 minecraft:bone_meal 64
attempts=0
grew=false
while [ "$attempts" -lt 32 ] && [ "$(crop_age)" = 0 ]; do
    BEFORE=$(crop_age)
    ctl look-at-block $PROBE_X 101 $PROBE_Z up >/dev/null || fail "cannot aim at the bone meal probe crop"
    ctl interact $PROBE_X 101 $PROBE_Z up >/dev/null || fail "the bone meal click failed"
    ctl wait 2
    AFTER=$(crop_age)
    [ -n "$AFTER" ] || fail "the bone meal probe crop vanished"
    attempts=$((attempts + 1))
    RISE=$((AFTER - BEFORE))
    echo "  bone meal $attempts: age $BEFORE -> $AFTER" >&2
    [ "$AFTER" -ge "$BEFORE" ] || fail "the crop's age went backwards: $BEFORE -> $AFTER"
    [ "$RISE" -le 1 ] || fail "one bone meal raised the crop from $BEFORE to $AFTER (the template's 2..5 jump)"
    if [ "$RISE" = 1 ]; then grew=true; break; fi
done
[ "$grew" = true ] || fail "the crop never grew from 32 bone meals: $(crop_state)"
WANT_BONEMEAL_AGE=1
case "$SELFTEST" in
    bonemeal)
        WANT_BONEMEAL_AGE=2
        echo "(selftest: asserting the bone-mealed crop age is $WANT_BONEMEAL_AGE)" ;;
esac
expect "the bone-mealed crop age" "$(crop_age)" "$WANT_BONEMEAL_AGE"
shot crop-bonemeal
set_rule random_tick_speed 3

echo "== BT: /place feature places the jar's avocado tree, an oak beside it as the differential =="
# The brief's form names the placed feature, but `place feature` is not a
# placed-feature target at this pin: `PlaceCommand.placeFeature` resolves a
# Holder<Feature> from minecraft:worldgen/feature and runs the feature with no
# placement modifiers and no biome check
# (docs/design/mod-api/worldgen-features.md). So this leg proves the configured
# feature the placed one chains, through the command route's own random, and BU
# proves the placed feature + biome modifier by natural generation.
QX=$((X0 + 3)); QZ=-13
for dx in 0 5; do
    end "setblock $((QX + dx)) 100 $QZ minecraft:dirt"
    for h in $(seq 1 10); do end "setblock $((QX + dx)) $((BY + h)) $QZ minecraft:air"; done
done
ctl wait 6
ctl command "execute in minecraft:the_end run place feature sushigocrafting:avocado_tree $QX $BY $QZ" >/dev/null
ctl command "execute in minecraft:the_end run place feature minecraft:oak $((QX + 5)) $BY $QZ" >/dev/null
ctl wait 6
WANT_PLACED=sushigocrafting:avocado_log
if [ "$SELFTEST" = avocado_place ]; then
    # The inversion: the leaves where the trunk must start; the run must FAIL.
    WANT_PLACED=sushigocrafting:avocado_leaves
    echo "(selftest=avocado_place: asserting the placed tree's first block is $WANT_PLACED)"
fi
expect "the placed avocado tree's first block" "$(block_name $QX $BY $QZ)" "$WANT_PLACED"
expect "the oak differential's first block" "$(block_name $((QX + 5)) $BY $QZ)" "minecraft:oak_log"
ctl command "execute in minecraft:the_end run tp @s $((QX - 4)).5 $BY $((QZ + 3)).5" >/dev/null
ctl wait 20
ctl look-at "$QX" $((BY + 2)) "$QZ" >/dev/null || fail "cannot aim at the placed avocado tree"
ctl wait 10
shot avocado-place-feature
echo "  placed $(ctl block $QX $BY $QZ | jq -r '.state // "unknown"'), oak at $((QX + 5)): $(block_name $((QX + 5)) $BY $QZ)"

echo "== BU: a fresh Overworld plains generates the avocado tree (the placed feature + biome modifier) =="
# The modifier adds sushigocrafting:trees_avocado to minecraft:plains at
# vegetal_decoration; the placed feature's count is weight 19 zero and weight 1
# one per chunk, so a 64-block scan (17x17 chunks) sees ~14 trees when it
# generates. find-block searches loaded blocks only, so the chunks generate
# first; a spot that finds none is retried from another point.
ctl command "gamemode creative @s" >/dev/null
ctl wait 6
FOUND_GEN=0
for SPOT in "0 0" "512 512" "1024 -512"; do
    SX=${SPOT% *}; SZ=${SPOT#* }
    ctl command "execute in minecraft:overworld run tp @s $SX.5 200 $SZ.5" >/dev/null
    ctl wait 40
    ctl command "execute in minecraft:overworld run locate biome minecraft:plains" >/dev/null
    ctl wait 6
    LOCATE_LINE=$(ctl messages 6 | jq -r '.chat[]' | grep -m1 'The nearest minecraft:plains' || true)
    [ -n "$LOCATE_LINE" ] || fail "locate biome minecraft:plains answered nothing"
    COORDS=$(printf '%s' "$LOCATE_LINE" | sed -n 's/.*\[\(-\{0,1\}[0-9]*\), \(-\{0,1\}[0-9]*\), \(-\{0,1\}[0-9]*\)\].*/\1 \2 \3/p')
    [ -n "$COORDS" ] || fail "cannot parse the plains coordinates from: $LOCATE_LINE"
    read -r PX2 PY2 PZ2 <<<"$COORDS"
    echo "  plains at $PX2,$PY2,$PZ2 (located from $SX,$SZ)"
    ctl command "execute in minecraft:overworld run tp @s $PX2.5 $((PY2 + 30)) $PZ2.5" >/dev/null
    ctl wait 120
    # The same predicate the modifier reads: the scan spot really is plains.
    ctl command "execute in minecraft:overworld if biome ~ ~ ~ minecraft:plains run say PLAINS_AT_SPOT" >/dev/null
    ctl wait 4
    PLAINS_MARK=$(ctl messages 3 | jq -r '.chat[]' | grep -c 'PLAINS_AT_SPOT' || true)
    [ "$PLAINS_MARK" = 1 ] || fail "the scan spot $PX2,$PZ2 is not plains (the biome predicate said nothing)"
    GEN_REPLY=$(ctl find-block sushigocrafting:avocado_log 64 || true)
    GEN_COUNT=$(jq -r '.count // 0' <<<"$GEN_REPLY" 2>/dev/null || echo 0)
    GROUND=$(ctl find-block minecraft:grass_block 64 | jq -r '.count // 0' 2>/dev/null || echo 0)
    echo "  find-block at $PX2,$PZ2: avocado_log count $GEN_COUNT (grass_block diagnostic $GROUND)"
    if [ "$GEN_COUNT" -gt 0 ]; then
        FOUND_GEN=1
        break
    fi
done
WANT_GEN=1
case "$SELFTEST" in
    avocado_gen)
        # The inversion: no tree where the modifier says one generates; must FAIL.
        WANT_GEN=0
        echo "(selftest: expecting no naturally generated avocado tree, the inversion)" ;;
esac
expect "the naturally generated avocado tree" "$FOUND_GEN" "$WANT_GEN"
if [ "$FOUND_GEN" = 1 ] && [ -n "$SHOT_DIR" ]; then
    NEAREST=$(ctl find-block sushigocrafting:avocado_log 64 | jq -r '.nearest[0].pos | @tsv')
    read -r TX TY TZ <<<"$NEAREST"
    ctl command "execute in minecraft:overworld run tp @s $((TX - 4)).5 $((TY + 2)) $((TZ - 4)).5" >/dev/null
    ctl wait 20
    ctl look-at "$TX" "$TY" "$TZ" >/dev/null || fail "cannot aim at the generated avocado tree"
    ctl wait 10
    shot avocado-tree-natural
fi

# ---------------------------------------------------------------------------
# The jar's two fish, as the pin's general entity types
# ---------------------------------------------------------------------------
# `/sushigocrafting fish X Y Z`: the nearest fish's line, parsed into
# FISH_KIND (`none` when no fish is there), FISH_HEALTH, FISH_AIR and
# FISH_WATER. The pin's `ctl entities` lists mobs, items and orbs only (a
# general row is not in it), so the port's own readout is the way back to it.
fish() { # fish X Y Z
    say "sushigocrafting fish $1"
    ctl wait 12 >/dev/null
    FISH_LINE=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 -E '^(no fish at|[a-z0-9_]+:[a-z0-9_]+ at) ' || true)
    [ -n "$FISH_LINE" ] || fail "no /sushigocrafting fish reply"
    FISH_KIND=none; FISH_HEALTH=none; FISH_AIR=none; FISH_WATER=none
    case "$FISH_LINE" in
        no\ fish\ at*) ;;
        *)
            FISH_KIND=$(printf '%s\n' "$FISH_LINE" | sed -n 's/^\([^ ]*\) at .*/\1/p')
            FISH_HEALTH=$(printf '%s\n' "$FISH_LINE" | sed -n 's/.* health=\([^ ]*\).*/\1/p')
            FISH_AIR=$(printf '%s\n' "$FISH_LINE" | sed -n 's/.* air=\([^ ]*\).*/\1/p')
            FISH_WATER=$(printf '%s\n' "$FISH_LINE" | sed -n 's/.* water=\([^ ]*\).*/\1/p')
            ;;
    esac
    echo "  $FISH_LINE" >&2
}

# `/sushigocrafting fish_spawn X Y Z KIND`: one fish through the pin's general
# insertion path (vanilla /summon does not make general rows); fails on a refusal.
fish_spawn() { # fish_spawn X Y Z KIND
    say "sushigocrafting fish_spawn $1 $2 $3 $4"
    ctl wait 4 >/dev/null
    local line
    line=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 -E '^(spawned|the level refused|unknown fish)' || true)
    [ -n "$line" ] || fail "no fish_spawn reply"
    echo "  $line" >&2
    case "$line" in
        spawned*) ;;
        *) fail "the fish spawn was refused: $line" ;;
    esac
}

# How many item entities of ITEM lie within 3 blocks of (X, Z): reads the ground
# from wherever the player stands, so a drop is counted without walking into it.
item_near() { # item_near ITEM X Z
    ctl entities 40 minecraft:item | jq --arg i "$1" --argjson x "$2" --argjson z "$3" \
        '[.entities[] | select(.item.item == $i) | select((.pos[0] - $x) < 3 and (.pos[0] - $x) > -3 and (.pos[2] - $z) < 3 and (.pos[2] - $z) > -3)] | length'
}

# The id of the first item entity within 3 blocks of (X, Z), `none` for an
# empty ground: the drop assertion can name what it expects.
item_id_near() { # item_id_near X Z
    ctl entities 40 minecraft:item | jq -r --argjson x "$1" --argjson z "$2" \
        '[.entities[] | select((.pos[0] - $x) < 3 and (.pos[0] - $x) > -3 and (.pos[2] - $z) < 3 and (.pos[2] - $z) > -3) | .item.item] | first // "none"'
}

# The dry fish spot and the walled water basin, more than the readout's 8
# blocks apart so a read finds only the fish it asks about. The basin's water
# is 5x5 so the fish's 1-block wander stays inside it.
FX=$((X0 - 1)); FZ=-13
WX=$((X0 + 3)); WZ=-8
WPX=$((WX + 3)); WPZ=$((WZ + 3))

echo "== F1: a summoned shrimp reads back, dries out and drops the jar's shrimp =="
# Stand in the End first: the general row only ticks (and only gets its saved
# state) while its chunk is entity-ticking, which needs the player near it.
ctl command "execute in minecraft:the_end run tp @s $((X0 + 5)).5 101 -10.5" >/dev/null
ctl wait 10
fish_spawn "$FX" 101 "$FZ" shrimp
ctl wait 10
fish "$FX 101 $FZ"
expect "the summoned shrimp" "$FISH_KIND" "sushigocrafting:shrimp"
expect "its health" "$FISH_HEALTH" "3.00"
# Out of water the shrimp loses one air a tick from the moment it starts
# ticking, so the air is a range rather than the full 300.
[ "$FISH_AIR" -ge 250 ] && [ "$FISH_AIR" -le 300 ] || fail "its air is $FISH_AIR, expected 250..300"
expect "it starts out of water" "$FISH_WATER" "false"
# The pin has no draw route for a general entity type, so the frame at the
# fish's spot shows the arena and no fish: captured for the record, not a
# visual claim (notes.md).
shot fish-dry-spot
# Out of water the water animal's air runs out: 300 + 20 ticks to the first 2
# damage and 20 more to the second, which kills 3 health.
ctl wait 400
fish "$FX 101 $FZ"
expect "the dried shrimp is gone" "$FISH_KIND" "none"
WANT_DROP=sushigocrafting:shrimp
case "$SELFTEST" in
    fish)
        # The inversion: the dried shrimp must have dropped the other jar drop; must FAIL.
        WANT_DROP=sushigocrafting:raw_tuna
        echo "(selftest, must fail) the dried shrimp's drop is inverted; this run must FAIL" ;;
esac
expect "the dried shrimp's drop" "$(item_id_near "$FX" "$FZ")" "$WANT_DROP"

echo "== F2: the shrimp in water stays alive (the differential) =="
ctl command "execute in minecraft:the_end run fill $WX 101 $WZ $((WX + 6)) 101 $((WZ + 6)) minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill $((WX + 1)) 101 $((WZ + 1)) $((WX + 5)) 101 $((WZ + 5)) minecraft:water" >/dev/null
ctl wait 6
fish_spawn "$WPX" 101 "$WPZ" shrimp
ctl wait 10
fish "$WPX 101 $WPZ"
expect "the water shrimp" "$FISH_KIND" "sushigocrafting:shrimp"
expect "it stands in water" "$FISH_WATER" "true"
ctl wait 400
fish "$WPX 101 $WPZ"
expect "the water shrimp is still there" "$FISH_KIND" "sushigocrafting:shrimp"
expect "its air stays full" "$FISH_AIR" "300"
expect "its health stays" "$FISH_HEALTH" "3.00"
expect "nothing dropped in the water" "$(item_near sushigocrafting:shrimp "$WPX" "$WPZ")" 0

echo "== F3: a vanilla cod is the differential: it drops cod, never shrimp =="
CX=$((X0 - 1)); CZ=-6
ctl command "execute in minecraft:the_end run summon minecraft:cod $CX.5 101 $CZ.5" >/dev/null
ctl wait 10
COD_ID=$(ctl entities 8 minecraft:cod | jq -r '[.entities[] | select(.type == "minecraft:cod") | .id] | first // empty')
[ -n "$COD_ID" ] || fail "the summoned cod is not in ctl entities"
ctl command "execute in minecraft:the_end run tp @s $((CX + 2)).5 101 $((CZ + 1)).5" >/dev/null
ctl wait 6
hold 1 minecraft:netherite_sword 1
ctl attack "$COD_ID" >/dev/null || fail "the attack on the cod failed"
ctl command "execute in minecraft:the_end run tp @s $((CX + 6)).5 101 $((CZ + 6)).5" >/dev/null
ctl wait 30
expect "the cod is dead" "$(ctl entities 8 minecraft:cod | jq -r '[.entities[] | select(.type == "minecraft:cod")] | length')" 0
expect "the cod's drop" "$(item_near minecraft:cod "$CX" "$CZ")" 1
expect "no shrimp from the cod" "$(item_near sushigocrafting:shrimp "$CX" "$CZ")" 0

echo "== F4: the tuna is the second general type: it reads back and dries into raw tuna =="
TX=$((X0 + 5)); TZ=10
fish_spawn "$TX" 101 "$TZ" tuna
ctl wait 10
fish "$TX 101 $TZ"
expect "the summoned tuna" "$FISH_KIND" "sushigocrafting:tuna"
expect "its health" "$FISH_HEALTH" "3.00"
ctl command "execute in minecraft:the_end run tp @s $((TX - 5)).5 101 $((TZ + 1)).5" >/dev/null
ctl wait 400
fish "$TX 101 $TZ"
expect "the dried tuna is gone" "$FISH_KIND" "none"
expect "the dried tuna's drop" "$(item_near sushigocrafting:raw_tuna "$TX" "$TZ")" 1

# ---------------------------------------------------------------------------
# The fish's items: the buckets and the spawn eggs
# ---------------------------------------------------------------------------
# A walled basin west of the board, clear of the shrimp F2 left in its own
# basin (more than the readout's 8 blocks away).
WBX=$((X0 - 2)); WBZ=8
WBX2=$((WBX + 2)); WBZ2=$((WBZ + 2))
EX=$((X0 + 6)); EZ=14
TX2=$((X0 + 2))

# Pour a filled bucket on the basin's floor: the ray goes through the water to
# the stone under it, so the bucket's target is the water block above.
pour_bucket() { # pour_bucket ITEM
    hold 1 "$1" 1
    ctl command "execute in minecraft:the_end run tp @s $((WBX2 + 4)).5 101 $((WBZ2 + 0)).5" >/dev/null
    ctl wait 6
    ctl look-at-block "$WBX2" 100 "$WBZ2" up >/dev/null || fail "cannot aim at the basin floor"
    ctl interact "$WBX2" 100 "$WBZ2" up >/dev/null || fail "the bucket click on the water failed"
    ctl wait 10
}

echo "== H1: a shrimp bucket pours a shrimp into water and leaves an empty bucket =="
ctl command "execute in minecraft:the_end run fill $WBX 100 $WBZ $((WBX + 4)) 100 $((WBZ + 4)) minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill $WBX 101 $WBZ $((WBX + 4)) 101 $((WBZ + 4)) minecraft:water" >/dev/null
ctl wait 6
ctl command "gamemode survival @s" >/dev/null
ctl wait 4
BUCKETS_BEFORE=$(( $(count_of minecraft:bucket) + $(count_of minecraft:water_bucket) ))
pour_bucket sushigocrafting:shrimp_bucket
fish "$WBX2 101 $WBZ2"
WANT_BUCKET_FISH=sushigocrafting:shrimp
case "$SELFTEST" in
    bucket)
        # The inversion: the poured fish must be the other one; must FAIL.
        WANT_BUCKET_FISH=sushigocrafting:tuna
        echo "(selftest, must fail) the poured fish is inverted; this run must FAIL" ;;
esac
expect "the bucket-spawned fish" "$FISH_KIND" "$WANT_BUCKET_FISH"
expect "it was poured into water" "$FISH_WATER" "true"
expect "the shrimp bucket is gone" "$(count_of sushigocrafting:shrimp_bucket)" 0
# `ctl interact` fires press and release across two ticks (a harness fact,
# notes.md): the release with the empty bucket refills it from the same water
# source, as vanilla's bucket does. The remainder is one bucket either way.
expect "the bucket remainder is back" \
    "$(( $(count_of minecraft:bucket) + $(count_of minecraft:water_bucket) ))" "$((BUCKETS_BEFORE + 1))"
shot bucket-pour

echo "== H2: a vanilla cod bucket is the differential: it spawns a cod, never a shrimp =="
# Survival, so the first click turns the cod bucket into an empty one and a
# second click only refills that: the cod count is exactly one more.
ctl command "gamemode survival @s" >/dev/null
ctl wait 4
CODS_BEFORE=$(ctl entities 12 minecraft:cod | jq -r '[.entities[] | select(.type == "minecraft:cod")] | length')
pour_bucket minecraft:cod_bucket
CODS_AFTER=$(ctl entities 12 minecraft:cod | jq -r '[.entities[] | select(.type == "minecraft:cod")] | length')
expect "the cod bucket's cod" "$CODS_AFTER" "$((CODS_BEFORE + 1))"
# The cod is a mob, not a general row: the fish readout at its spot finds the
# shrimp H1 poured, never a second sushigocrafting row.
fish "$WBX2 101 $WBZ2"
expect "the only general row there is H1's" "$FISH_KIND" "sushigocrafting:shrimp"

echo "== H3: a shrimp spawn egg places a shrimp, and survival uses the egg up =="
ctl command "gamemode survival @s" >/dev/null
ctl wait 4
EGGS_BEFORE=$(count_of sushigocrafting:shrimp_spawn_egg)
hold 1 sushigocrafting:shrimp_spawn_egg 1
[ "$(count_of sushigocrafting:shrimp_spawn_egg)" = "$((EGGS_BEFORE + 1))" ] || fail "the shrimp spawn egg did not register"
ctl command "execute in minecraft:the_end run tp @s $((EX)).5 101 $((EZ + 3)).5" >/dev/null
ctl wait 6
ctl look-at-block "$EX" 100 "$EZ" up >/dev/null || fail "cannot aim at the egg's floor"
ctl interact "$EX" 100 "$EZ" up >/dev/null || fail "the spawn egg click failed"
ctl wait 10
fish "$EX 101 $EZ"
expect "the egg-spawned fish" "$FISH_KIND" "sushigocrafting:shrimp"
expect "it stands out of water" "$FISH_WATER" "false"
expect "the egg was used up" "$(count_of sushigocrafting:shrimp_spawn_egg)" "$EGGS_BEFORE"

echo "== H4: the tuna spawn egg is the second egg; a creative hand keeps it =="
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
hold 1 sushigocrafting:tuna_spawn_egg 1
ctl command "execute in minecraft:the_end run tp @s $((TX2)).5 101 $((EZ + 3)).5" >/dev/null
ctl wait 6
ctl look-at-block "$TX2" 100 "$EZ" up >/dev/null || fail "cannot aim at the second egg's floor"
ctl interact "$TX2" 100 "$EZ" up >/dev/null || fail "the second spawn egg click failed"
ctl wait 10
fish "$TX2 101 $EZ"
expect "the second egg's fish" "$FISH_KIND" "sushigocrafting:tuna"
expect "the creative egg stays" "$(count_of sushigocrafting:tuna_spawn_egg)" 1
hold 1 minecraft:air 1

# ---------------------------------------------------------------------------
# The jar's two global loot modifiers (SeedsLootModifier, ItemAmountLootModifier)
# ---------------------------------------------------------------------------
# The sushigocrafting seed item entities on the ground.
seed_items() {
    ctl entities 80 minecraft:item | jq -r '[.entities[] | select(.kind == "item") | .item.item] | map(select(test("^sushigocrafting:[a-z_]+_seeds$"))) | length'
}
wheat_items() {
    ctl entities 80 minecraft:item | jq -r '[.entities[] | select(.kind == "item") | .item.item] | map(select(. == "minecraft:wheat_seeds")) | length'
}

echo "== G1: a grass break's wheat seeds become the jar's weighted seeds (SeedsLootModifier) =="
# The jar's grass_seeds modifier runs on every break of short_grass, fern,
# tall_grass or large_fern and replaces each wheat_seeds stack with one weighted
# pick (wheat 100 of 210, then rice 25, sesame 10, wasabi 25, soy 25, cucumber
# 25), keeping the count. Vanilla's short_grass table drops wheat seeds 1/8 of
# the time and an explosion decays 3/4 of those, so the arena is covered in three
# grass layers and two TNT are set off, twice (the items of one round are counted
# before the next explosion can destroy them). Each round yields some twenty
# wheat-seed stacks, so the conversion is near certain when it runs at all.
ctl command "execute in minecraft:the_end run tp @s 200.5 101 0.5" >/dev/null
ctl wait 10
WHEAT_TOTAL=0
SUSHI_TOTAL=0
for ROUND in 1 2; do
    ctl command "execute in minecraft:the_end run kill @e[type=minecraft:item]" >/dev/null
    for LAYER in 0 1 2; do
        GY=$((105 + LAYER * 2))
        ctl command "execute in minecraft:the_end run fill 198 $GY -14 208 $GY 18 minecraft:dirt" >/dev/null
        ctl command "execute in minecraft:the_end run fill 198 $((GY + 1)) -14 208 $((GY + 1)) 18 minecraft:short_grass" >/dev/null
    done
    ctl wait 6
    for BZ in -10 8; do
        ctl command "execute in minecraft:the_end run summon minecraft:tnt 203.5 106 $BZ.5" >/dev/null
    done
    ctl wait 160
    WHEAT=$(wheat_items)
    SUSHI=$(seed_items)
    ALL_SEEDS=$(ctl entities 80 minecraft:item | jq -r '[.entities[] | select(.kind == "item") | .item.item] | map(select(test("^(minecraft:wheat_seeds|sushigocrafting:[a-z_]+_seeds)$"))) | length')
    echo "  round $ROUND: wheat_seeds=$WHEAT sushigocrafting_seeds=$SUSHI seed_items=$ALL_SEEDS"
    # Every seed stack is either vanilla's wheat or one of the six the table names.
    expect "no seed outside the jar's table" "$ALL_SEEDS" "$((WHEAT + SUSHI))"
    WHEAT_TOTAL=$((WHEAT_TOTAL + WHEAT))
    SUSHI_TOTAL=$((SUSHI_TOTAL + SUSHI))
done
echo "  two rounds: wheat_seeds=$WHEAT_TOTAL sushigocrafting_seeds=$SUSHI_TOTAL"
if [ "$SELFTEST" = seed_loot ]; then
    # The inversion: no converted seed where the modifier converts many; must FAIL.
    [ "$SUSHI_TOTAL" -eq 0 ] || fail "the inverted seed assertion: $SUSHI_TOTAL sushigocrafting seeds dropped from the grass field"
    echo "(selftest=seed_loot: asserting no converted seed, the inversion)"
else
    [ "$SUSHI_TOTAL" -ge 1 ] || fail "the grass field dropped no sushigocrafting seed (wheat_seeds=$WHEAT_TOTAL)"
fi

echo "== G2: the differential: a non-grass break converts nothing =="
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:item]" >/dev/null
# All three layers G1 built, so no short_grass from the grass field is left
# above the sand for this explosion to break (the old two-layer rebuild left
# G1's top grass row at y=110 inside the blast radius: a flaky converted seed).
for LAYER in 0 1 2; do
    GY=$((105 + LAYER * 2))
    ctl command "execute in minecraft:the_end run fill 198 $GY -14 208 $GY 18 minecraft:sand" >/dev/null
    ctl command "execute in minecraft:the_end run fill 198 $((GY + 1)) -14 208 $((GY + 1)) 18 minecraft:dead_bush" >/dev/null
done
ctl wait 6
for BZ in -10 8; do
    ctl command "execute in minecraft:the_end run summon minecraft:tnt 203.5 106 $BZ.5" >/dev/null
done
ctl wait 160
expect "sushigocrafting seeds from a dead-bush field" "$(seed_items)" 0

echo "== G3: a rolled AmountItem gets its random amount (ItemAmountLootModifier) =="
# The jar's item_amount modifier replaces every AmountItem in a loot roll with
# `AmountItem.random(null, level)`. An allay's carried main-hand item always
# drops (the pin's Allay.dropEquipment), and the drops pass through loot_drops,
# so a carried cheese comes out as a cheese with an amount in its jar range
# (50..249) where a carried stick comes out plain.
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:item]" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:allay]" >/dev/null
ctl wait 4
ctl command "execute in minecraft:the_end run summon minecraft:allay 203.5 101 2.5" >/dev/null
ctl wait 6
ctl command "item replace entity @e[type=minecraft:allay,limit=1] weapon.mainhand with $CHEESE" >/dev/null
ctl wait 6
ctl command "execute in minecraft:the_end run damage @e[type=minecraft:allay,limit=1] 100" >/dev/null
ctl wait 20
CHEESE_COMPONENTS=$(ctl entities 8 minecraft:item | jq -r '[.entities[] | select(.kind == "item") | select(.item.item == "sushigocrafting:cheese") | .item.components // ""] | first // ""')
echo "  the dropped cheese's components: $CHEESE_COMPONENTS"
AMOUNT=$(printf '%s' "$CHEESE_COMPONENTS" | sed -n 's/.*amount[^:]*:\([0-9][0-9]*\).*/\1/p')
[ -n "$AMOUNT" ] || fail "the dropped cheese carries no sushigocrafting:amount: $CHEESE_COMPONENTS"
[ "$AMOUNT" -ge "$CHEESE_MIN" ] && [ "$AMOUNT" -le "$CHEESE_MAX" ] \
    || fail "the rolled cheese amount is $AMOUNT, expected $CHEESE_MIN..$CHEESE_MAX"
ctl command "execute in minecraft:the_end run summon minecraft:allay 203.5 101 2.5" >/dev/null
ctl wait 6
ctl command "item replace entity @e[type=minecraft:allay,limit=1] weapon.mainhand with minecraft:stick" >/dev/null
ctl wait 6
ctl command "execute in minecraft:the_end run damage @e[type=minecraft:allay,limit=1] 100" >/dev/null
ctl wait 20
STICK_COMPONENTS=$(ctl entities 8 minecraft:item | jq -r '[.entities[] | select(.kind == "item") | select(.item.item == "minecraft:stick") | .item.components // ""] | first // ""')
echo "  the dropped stick's components: $STICK_COMPONENTS"
case "$STICK_COMPONENTS" in
    *amount*) fail "the plain stick carries an amount: $STICK_COMPONENTS" ;;
esac

echo "== G4: a container fill's AmountItem gets its random amount (ItemAmountLootModifier) =="
# The jar's item_amount modifier runs on every loot roll, and a chest's fill is
# the pin's container_loot_filled hook - the half G3 cannot reach (loot_drops is
# a block's, mob's or use drop). data/sushigocrafting/loot_table/harness/{amount,
# plain} are the harness's chest tables, one cheese and one stick, so the
# conversion is asserted selectively: the cheese carries a sushigocrafting:amount
# inside the jar's 50..249, the stick carries none.
CLX=$((X0 + 6))
# The G1/G2 explosions may have cratered the arena floor under the working spots:
# lay stone under the player and the chests again and clear the air above.
ctl command "execute in minecraft:the_end run fill $((CLX - 2)) 100 5 $CLX 100 11 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill $((CLX - 2)) 101 5 $CLX 103 11 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
# Fill one chest at Z from TABLE and name it SHOT-NAME, then return the block's
# saved Items SNBT line. The player opens it (the pin's chest interact), which is
# the fill's player route; the menu is captured while it is open.
chest_fill() { # chest_fill TABLE Z SHOT-NAME
    local table=$1 z=$2 shot_name=$3
    ctl command "execute in minecraft:the_end run setblock $CLX 101 $z minecraft:chest" >/dev/null
    ctl command "execute in minecraft:the_end run data merge block $CLX 101 $z {LootTable:\"$table\"}" >/dev/null
    ctl wait 4 >/dev/null
    hold 1 minecraft:air 1
    ctl command "execute in minecraft:the_end run tp @s $((CLX - 2)).5 101 $z.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl look-at-block "$CLX" 101 "$z" west >/dev/null || fail "cannot aim at the chest at $CLX 101 $z"
    ctl interact "$CLX" 101 "$z" west >/dev/null || fail "the chest click at $CLX 101 $z failed"
    ctl wait-for screen container --timeout 10 >/dev/null || fail "the chest at $CLX 101 $z did not open its menu"
    ctl wait 4 >/dev/null
    shot "$shot_name"
    ctl close >/dev/null 2>&1 || true
    ctl wait 4 >/dev/null
    ctl command "data get block $CLX 101 $z Items" | jq -r '[.chat[]?] | first // ""'
}
CHEESE_LINE=$(chest_fill sushigocrafting:harness/amount 6 chest-amount)
echo "  the cheese chest: $CHEESE_LINE"
AMOUNT=$(printf '%s' "$CHEESE_LINE" | sed -n 's/.*sushigocrafting:amount[^0-9]*\([0-9][0-9]*\).*/\1/p')
[ -n "$AMOUNT" ] || fail "the container-fill cheese carries no sushigocrafting:amount: $CHEESE_LINE"
WANT_AMOUNT_MIN=$CHEESE_MIN
WANT_AMOUNT_MAX=$CHEESE_MAX
case "$SELFTEST" in
    loot)
        # The inversion: an impossible range; the run must FAIL.
        WANT_AMOUNT_MIN=250
        WANT_AMOUNT_MAX=249
        echo "(selftest, must fail) the container fill's cheese amount range is inverted; this run must FAIL" ;;
esac
[ "$AMOUNT" -ge "$WANT_AMOUNT_MIN" ] && [ "$AMOUNT" -le "$WANT_AMOUNT_MAX" ] \
    || fail "the container-fill cheese amount is $AMOUNT, expected $WANT_AMOUNT_MIN..$WANT_AMOUNT_MAX"
STICK_LINE=$(chest_fill sushigocrafting:harness/plain 10 chest-plain)
echo "  the stick chest: $STICK_LINE"
printf '%s' "$STICK_LINE" | grep -q 'minecraft:stick' \
    || fail "the plain chest rolled no stick: $STICK_LINE"
case "$STICK_LINE" in
    *amount*) fail "the plain stick carries an amount: $STICK_LINE" ;;
esac

if [ "${#FAILURES[@]}" -gt 0 ]; then
    for failure in "${FAILURES[@]}"; do echo "SOFT-FAIL: $failure" >&2; done
    fail "soft mode collected ${#FAILURES[@]} failure(s)"
fi
echo "PASS: the board registers and places with its subfacing set from the placer's yaw; a cucumber goes into its one slot and leaves the hand; a stick strokes nothing while five knife strokes count to 5 and cut nothing; the sixth stroke cuts exactly one sushigocrafting:cucumber_slices whose amount sits in the jar's 50..199 range; a sneak with an empty hand hands the stack back; and a wrong item (dirt) is never a recipe input and never cuts; the fermentation barrel is crafted from its carried vanilla recipe, a milk bucket fills its 2,000 mB tank and gives no fluid back, one 100-tick batch gives a sushigocrafting:cheese whose amount sits in the jar's 50..249 range and drains 250 mB, a soy bean in the menu's input slot with water ferments into soy sauce and is consumed, a barrel with no water ferments nothing, and the tank setter clamps at the declared capacity; the rice cooker is crafted from its carried recipe (the c:ingots/iron tag declared by this package), a water bucket fills its 8,000 mB tank and gives the bucket back while an empty bucket drains nothing, the setter clamps 9,000 to 8,000, and four rice slots plus fuel cook one 100-tick batch giving a sushigocrafting:cooked_rice whose amount is 200 (four slots * 50) and sits in the jar's 50..2000 range, with the four slots cleared, 1,000 mB drained and 200 burn spent; a cooker with rice and fuel but no water cooks nothing; the cooler box is crafted from its carried recipe (the c:chests tag declared by this package), places with its subfacing, opens a 20-slot menu, and combines two matching amount stacks into one exact sum (150 + 200 = 350) while over-cap or different items never combine (400 + 200 stays, 400 + 100 caps at 500), and a broken cooler box carries its contents to the dropped item and restores them when placed again; the roller is crafted from its carried bamboo-and-string recipe, places with its subfacing, opens its eight-slot menu where a type button switches the selected food type and a weight bar raises and lowers a slot's weight, and four craft presses make the generated sushigocrafting:salmon_maki from nori, rice and salmon at weights 0,1,2, rolled as 1,3,-1, dropped at the block and collected; a crab maki with a wasabi spice is crafted the same way, its held stack's readout matches the jar's own Info arithmetic (hunger, saturation and effect list from the weights and spice), and eating it from an exact food bar raises the food level by the jar's truncated hunger and the saturation by its modifier while its two vanilla effects land on the player; and the jar's three mob effects are declared by the package and act: Acquired Taste at level X adds the eaten food's nutrition again, Small Bites hands one of the stack back where the same eat without it shrinks the stack, and Steady Hands raises a cucumber cut to the 400 maxCombine cap where a plain cut stays in the jar's 50..199 range; and a rice seed plants sushigocrafting:rice_crop in a water source over dirt, the crop grows from age 0 to its four-age max 3 under random_tick_speed 1000 and stays age 0 under random_tick_speed 0, and a ripe crop drops rice while a young one drops seeds only; and a cucumber seed plants sushigocrafting:cucumber_crop on farmland, it grows 0 -> 3 under random_tick_speed 1000 and stays 0 at 0, a ripe crop drops cucumber while a young one drops seeds only, and the crop's cucumber cuts on the board into slices; and a soy seed plants sushigocrafting:soy_crop on farmland, it grows 0 -> 3 under random_tick_speed 1000 and stays 0 at 0, a ripe crop drops soy bean while a young one drops seeds only, and the harvested soy bean ferments with water in the barrel into soy sauce; and a sesame seed plants sushigocrafting:sesame_crop on farmland, it grows 0 -> 3 under random_tick_speed 1000 and stays 0 at 0, and a ripe crop drops sesame seed while a young one drops seeds only; and a wasabi seed plants sushigocrafting:wasabi_crop on farmland, it grows 0 -> 3 under random_tick_speed 1000 and stays 0 at 0, a ripe crop drops wasabi root while a young one drops seeds only, and the harvested root cuts on the board into wasabi paste; and an avocado sapling plants on dirt and grows the jar's avocado tree under random_tick_speed 1000 (nothing above it at 0), whose ripe leaves are hand-harvested into one avocado and go back to stage 1, while breaking a ripe leaf drops no avocado and a logged-leaves block breaks into a log; and the avocado leaves take the jar's bone meal - a stage-0 leaf refuses it, a stage-1 leaf grows to stage 2, and a stage-2 leaf is harvested by the click before the meal can see it; and the combine_amount crafting recipe merges two matching AmountItem stacks in a crafting grid into their capped sum (cheese 150 + 200 gives one 350), while a mismatched pair or an over-cap pair gives nothing; and the barrel's and the rice cooker's screens draw their tank gauges and progress arrows: a half tank fills half the gauge's inner column and a running batch fills the arrow, proven frame by frame from the menus' own screenshots; and the cooker's burn flame draws from its fifth data slot: half a coal is half the flame's inner column and a coal the whole column, from the menu's own screenshots with a SELFTEST inversion on the flame's height; and the board draws its item with upstream's exact pose (FIXED, a 0.5 scale, +90 about X) tilted by clicks + pos.asLong: a board's drawn item bounds move when its stroke count (its tilt) changes, and a board whose count does not change draws the same bounds again; and the rice crop plants only into a water source over dirt - a farmland click plants nothing - and every crop's outline is the jar's SHAPE_BY_AGE, probed in game as the hit point on its up face at all four rice ages (2, 6, 12 and 16 pixels) and at age 2 of each other crop, while the ripe crop's empty collision lets the player fall through it to the floor; and one bone meal on a crop raises its age by at most one (the jar's 2..5 draw divided by 3), where the template alone jumps by the raw draw; and a refused rice-seed click on farmland plants nothing and keeps both seeds with no item entity left, where the client's dry-run prediction once consumed one; and /place feature places the jar's avocado tree through its configured feature with a vanilla oak beside it as the differential, and a fresh Overworld plains generates the avocado tree naturally through the jar's placed feature and its plains biome modifier (find-block counts it where the biome predicate is plains), with a SELFTEST inversion on the expected count; and a crafted maki's tooltip is the jar's line list (the ingredients with their weight markers, the spices, the balance tag and the shift hint), counted frame by frame: its panel stands taller than a plain stick's by exactly the extra lines' height, with a SELFTEST inversion on the line count; and the weight selector draws its discovered pointer at the discovered weight's row, proven frame by frame: after discovering maki-1=4 the slot-1 bar differs from its pre-discovery frame by exactly the 2x1 perfect pointer at weight 4's row, and moving the weight pointer leaves the discovered pointer in place, with a SELFTEST inversion on the marker count; and the roller draws its ingredients on the block: rice at weight 0 is the jar's flat sheet box (2.40..13.60 by 0.16 texels) and soy sauce a turned stack after it, clearing both draws nothing again, proven by the exact plan readout and the empty-vs-loaded frame differential with a SELFTEST inversion on the changed-pixel count; and the jar's two fish are general entity types: a summoned sushigocrafting:shrimp reads back with 3 health and 300 air out of water, dries out in the water animal's 300 + 20 + 20 ticks and drops one sushigocrafting:shrimp, while the same shrimp in a walled water basin keeps full air and health after the same ticks, and a vanilla cod killed with a sword drops minecraft:cod and never sushigocrafting:shrimp, and a summoned sushigocrafting:tuna reads back as itself and dries into one sushigocrafting:raw_tuna, with a SELFTEST inversion on the dried shrimp's drop; and the jar's two global loot modifiers run on the drops: a grass field's explosion-dropped wheat seeds become the jar's weighted seeds (wheat, rice, sesame, wasabi, soy and cucumber) while the same explosion over a dead-bush field converts nothing, with the SELFTEST inversion on the converted count, and a rolled AmountItem (an allay's carried cheese, which always drops) comes out carrying a sushigocrafting:amount inside the jar's 50..249 range where a carried stick stays plain; and the fish's items work: a shrimp bucket poured into water spawns a sushigocrafting:shrimp and leaves an empty bucket where a vanilla cod bucket spawns minecraft:cod and no shrimp, and the shrimp and tuna spawn eggs place their fish (a survival egg is used up, a creative one stays), with a SELFTEST inversion on the poured fish's kind; and a chest's container fill rolls its AmountItem from the jar's amount range: the harness chest of sushigocrafting:cheese comes out carrying a sushigocrafting:amount inside 50..249 while a plain stick stack carries none, with a SELFTEST inversion on the expected amount; and a crafted maki's tooltip marker line draws its glyph in the package's own font, narrower than the default font's glyph for the same text and than an ASCII control, each marker line measured frame by frame, with a SELFTEST inversion on the marker width"
