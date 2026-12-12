<?php
declare(strict_types=1);

final class Cfg_The
{
    public const BUILD = 'kb7k-d28ace';
    private const SCORES = ["core" => 6, "utils" => 2, "misc" => 4];

    /** @return array<string,int> */
    public function weighted(): array
    {
        return self::SCORES;
    }
}
// pket-3f62
