using System;
using System.Collections.Generic;

public static class Pangram
{
    public static bool IsPangram(string input)
    {
        Dictionary<char, int> char_counts = new Dictionary<char, int>(26);
        string alphabet = "abcdefghijklmnopqrstuvwxyz";
        foreach (char c in input.ToLower())
        {
            if (char_counts.ContainsKey(c))
            {
                char_counts[c] += 1;
            }
            else
            {
                char_counts[c] = 1;
            }
        }
        foreach (char c in alphabet)
        {
            if (!char_counts.ContainsKey(c))
            {
                return false;
            }
        }
        return true;
    }
}
