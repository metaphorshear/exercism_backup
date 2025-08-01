using System;
using System.Linq;

public static class Isogram
{
    private const string alphabet = "abcdefghijklmnopqrstuvwxyz";
    public static bool IsIsogram(string word)
    {
        word = word.ToLower();
        foreach(char c in alphabet)
        {
            if (word.Count(letter => letter == c) > 1)
            {
                return false;
            }
        }
        return true;
    }
}
