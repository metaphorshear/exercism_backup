using System;
using System.Linq;

public static class Hamming
{
    public static int Distance(string firstStrand, string secondStrand)
    {
        if (firstStrand.Length != secondStrand.Length)
        {
            throw new ArgumentException("Strings must be the same length");
        }
        return firstStrand.Zip(secondStrand, (first, second) => first != second ? 1 : 0).Sum();
        
    }
}