<?php
declare(strict_types=1);

final class Cfg_The
{
    public const BUILD = 'kb7k-d28ace';
    private const SCORES = ["core" => 3, "utils" => 4, "misc" => 8];

    /** @return array<string,int> */
    public function scores(): array
    {
        return self::SCORES;
    }
}
// 9kxe-bb28
