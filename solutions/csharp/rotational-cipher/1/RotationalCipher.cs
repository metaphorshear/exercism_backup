using System.Text;

public static class RotationalCipher
{
    public static string Rotate(string text, int shiftKey)
    {
        StringBuilder result = new StringBuilder();
        foreach (char c in text)
        {
            if (!char.IsLetter(c)) {
                result.Append(c);
            }
            else if (char.IsUpper(c))
            {
                result.Append((char)(((c - 'A' + shiftKey) % 26) + 'A'));
            }
            else
            {
                result.Append((char)(((c - 'a' + shiftKey) % 26) + 'a'));
            }
        }
        return result.ToString();
    }
}