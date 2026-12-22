# Parse Git zero-context hunks and LLVM LCOV lines. Compare exact counts, without rounding.
function threshold(label, hit, total, minimum) {
    printf "%s %d/%d, min %d%%\n", label, hit, total, minimum
    if (100 * hit < minimum * total) failed = 1
}
FILENAME == ARGV[1] && /^\+\+\+ b\// { path = root substr($0, 7) }
FILENAME == ARGV[1] && /^@@ / {
    count = split(substr($3, 2), hunk, ",") == 1 ? 1 : hunk[2]
    for (i = 0; i < count; i++) changed[path, hunk[1] + i] = 1
}
FILENAME == ARGV[2] && /^SF:/ {
    path = substr($0, 4)
    engine = index(path, root "crates/engine/src/") == 1
}
FILENAME == ARGV[2] && /^DA:/ {
    split(substr($0, 4), data, ",")
    if ((path, data[1]) in changed) {
        additions++
        covered += data[2] > 0
    }
}
FILENAME == ARGV[2] && /^(LF|LH|BRF|BRH):/ {
    split($0, data, ":")
    total[data[1]] += data[2]
    if (engine) core[data[1]] += data[2]
}
END {
    threshold("host lines", total["LH"], total["LF"], 80)
    threshold("host branches", total["BRH"], total["BRF"], 70)
    threshold("core lines", core["LH"], core["LF"], 85)
    threshold("core branches", core["BRH"], core["BRF"], 75)
    threshold("new lines", covered, additions, 60)
    if (!total["LF"] || !core["LF"] || failed) exit 1
}
