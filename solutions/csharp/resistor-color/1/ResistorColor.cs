using System;

public static class ResistorColor
{
    enum Color {
        black, brown, red, orange, yellow, green, blue, violet, grey, white
    }
    public static int ColorCode(string color)
    {
        return (int) Enum.Parse(typeof(Color), color, true);
    }

    public static string[] Colors()
    {
        return Enum.GetNames(typeof(Color));
    }
}