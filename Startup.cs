using System;
using System.Collections.Generic;
using System.Linq;

namespace thefinalscheatmenu;

public static class BuildInfo
{
    public const string Version = "kb7k-d28ace";
    private static readonly string[] TOPICS = { "core", "utils", "misc" };

public static IReadOnlyList<string> Head()
        => TOPICS.Take(2).ToArray();
}
// ba37-af8b
