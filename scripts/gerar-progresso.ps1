<#
.SYNOPSIS
Gera docs/progresso.gif, a barra animada de progresso do README.

.EXAMPLE
powershell -ExecutionPolicy Bypass -File .\scripts\gerar-progresso.ps1 -Porcentagem 85
#>
param(
    [ValidateRange(0, 100)][int]$Porcentagem = 85,
    [string]$Saida = (Join-Path $PSScriptRoot '..\docs\progresso.gif')
)
$ErrorActionPreference = 'Stop'
if ($PSVersionTable.PSEdition -eq 'Core') {
    # O C# abaixo compila direto contra o System.Drawing do Windows PowerShell 5.1, que vem com todo Windows.
    & powershell.exe -NoProfile -ExecutionPolicy Bypass -File $PSCommandPath -Porcentagem $Porcentagem -Saida $Saida
    exit $LASTEXITCODE
}
Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.IO;

public static class BarraProgresso
{
    static readonly Color Fundo = Color.FromArgb(0x10, 0x10, 0x1A);
    static readonly Color Trilho = Color.FromArgb(0x30, 0x30, 0x44);
    static readonly Color Rosa = Color.FromArgb(0xE9, 0x4E, 0xAA);
    static readonly Color Brilho = Color.FromArgb(0xFF, 0xB9, 0xDF);
    static readonly Color Titulo = Color.FromArgb(0xF6, 0xEA, 0xFA);
    static readonly Color Numero = Color.FromArgb(0xF5, 0x86, 0xC6);
    const int L = 800, A = 112, X0 = 24, X1 = 776, Y0 = 61, ALT = 24, QUADROS = 24;

    static GraphicsPath Arredondado(float x, float y, float w, float h)
    {
        var p = new GraphicsPath();
        float d = Math.Min(h, w);
        p.AddArc(x, y, d, h, 90, 180);
        p.AddArc(x + w - d, y, d, h, 270, 180);
        p.CloseFigure();
        return p;
    }

    // Texto como contorno, posicionado pela caixa real dos pixels (borda esquerda ou direita e topo).
    static void Texto(Graphics g, string s, float tamanho, Color cor, float x, float topo, bool direita)
    {
        using (var f = new FontFamily("Segoe UI"))
        using (var p = new GraphicsPath())
        {
            p.AddString(s, f, (int)FontStyle.Bold, tamanho, new PointF(0, 0), StringFormat.GenericTypographic);
            var c = p.GetBounds();
            using (var m = new Matrix()) { m.Translate((direita ? x - c.Right : x - c.Left), topo - c.Top); p.Transform(m); }
            using (var b = new SolidBrush(cor)) g.FillPath(b, p);
        }
    }

    public static List<Bitmap> Quadros(int pct)
    {
        var lista = new List<Bitmap>();
        float fim = X0 + (X1 - X0) * pct / 100f;
        for (int k = 0; k < QUADROS; k++)
        {
            var bmp = new Bitmap(L, A, PixelFormat.Format32bppArgb);
            using (var g = Graphics.FromImage(bmp))
            {
                g.SmoothingMode = SmoothingMode.AntiAlias;
                g.Clear(Fundo);
                Texto(g, "PROGRESSO DO PROJETO", 21f, Titulo, 26, 22, false);
                Texto(g, "~" + pct + "%", 26f, Numero, 762, 23, true);
                using (var t = Arredondado(X0, Y0, X1 - X0, ALT)) using (var b = new SolidBrush(Trilho)) g.FillPath(b, t);
                if (fim - X0 >= 1)
                    using (var r = Arredondado(X0, Y0, fim - X0, ALT))
                    {
                        using (var b = new SolidBrush(Rosa)) g.FillPath(b, r);
                        // Brilho de 59 px que atravessa a parte cheia, recortado pela barra.
                        float passo = Math.Max(0, fim - X0 - 22 - 59) / (QUADROS - 1);
                        g.SetClip(r);
                        using (var s = Arredondado(X0 + 11 + passo * k, 64, 59, 5)) using (var b = new SolidBrush(Brilho)) g.FillPath(b, s);
                        g.ResetClip();
                    }
            }
            lista.Add(bmp);
        }
        return lista;
    }

    public static void SalvarGif(List<Bitmap> quadros, string caminho, int atrasoCs)
    {
        // Paleta global: as 256 cores mais frequentes; as demais vão para a mais próxima.
        var freq = new Dictionary<int, int>();
        foreach (var q in quadros) foreach (int c in Pixels(q)) { int n; freq.TryGetValue(c, out n); freq[c] = n + 1; }
        var cores = new List<KeyValuePair<int, int>>(freq);
        cores.Sort((a, b) => b.Value.CompareTo(a.Value));
        var paleta = new List<int>();
        for (int i = 0; i < Math.Min(256, cores.Count); i++) paleta.Add(cores[i].Key);
        while (paleta.Count < 256) paleta.Add(0);
        var indice = new Dictionary<int, byte>();
        using (var o = new BinaryWriter(File.Create(caminho)))
        {
            o.Write(new[] { (byte)'G', (byte)'I', (byte)'F', (byte)'8', (byte)'9', (byte)'a' });
            o.Write((ushort)L); o.Write((ushort)A); o.Write((byte)0xF7); o.Write((byte)0); o.Write((byte)0);
            foreach (int c in paleta) { o.Write((byte)(c >> 16)); o.Write((byte)(c >> 8)); o.Write((byte)c); }
            o.Write(new byte[] { 0x21, 0xFF, 11 }); o.Write(System.Text.Encoding.ASCII.GetBytes("NETSCAPE2.0"));
            o.Write(new byte[] { 3, 1, 0, 0, 0 });
            foreach (var q in quadros)
            {
                o.Write(new byte[] { 0x21, 0xF9, 4, 4 }); o.Write((ushort)atrasoCs); o.Write((byte)0); o.Write((byte)0);
                o.Write((byte)0x2C); o.Write((ushort)0); o.Write((ushort)0); o.Write((ushort)L); o.Write((ushort)A); o.Write((byte)0);
                var px = Pixels(q);
                var idx = new byte[px.Length];
                for (int i = 0; i < px.Length; i++)
                {
                    byte b;
                    if (!indice.TryGetValue(px[i], out b)) { b = MaisProxima(paleta, px[i]); indice[px[i]] = b; }
                    idx[i] = b;
                }
                o.Write((byte)8);
                var dados = Lzw(idx);
                for (int i = 0; i < dados.Length; i += 255)
                {
                    int n = Math.Min(255, dados.Length - i);
                    o.Write((byte)n); o.Write(dados, i, n);
                }
                o.Write((byte)0);
            }
            o.Write((byte)0x3B);
        }
    }

    static int[] Pixels(Bitmap b)
    {
        var d = b.LockBits(new Rectangle(0, 0, b.Width, b.Height), ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
        var px = new int[b.Width * b.Height];
        System.Runtime.InteropServices.Marshal.Copy(d.Scan0, px, 0, px.Length);
        b.UnlockBits(d);
        for (int i = 0; i < px.Length; i++) px[i] &= 0xFFFFFF;
        return px;
    }

    static byte MaisProxima(List<int> paleta, int c)
    {
        int melhor = 0; long dist = long.MaxValue;
        for (int i = 0; i < paleta.Count; i++)
        {
            int p = paleta[i];
            long dr = ((p >> 16) & 255) - ((c >> 16) & 255), dg = ((p >> 8) & 255) - ((c >> 8) & 255), db = (p & 255) - (c & 255);
            long d = dr * dr + dg * dg + db * db;
            if (d < dist) { dist = d; melhor = i; }
        }
        return (byte)melhor;
    }

    // LZW do GIF com código mínimo de 8 bits; o dicionário recomeça ao chegar em 4096 códigos.
    static byte[] Lzw(byte[] idx)
    {
        var saida = new List<byte>();
        int acum = 0, nbits = 0, tam = 9, limpar = 256, fimc = 257, prox = 258;
        var dic = new Dictionary<int, int>();
        Action<int> emitir = code => { acum |= code << nbits; nbits += tam; while (nbits >= 8) { saida.Add((byte)acum); acum >>= 8; nbits -= 8; } };
        emitir(limpar);
        int atual = idx[0];
        for (int i = 1; i < idx.Length; i++)
        {
            int chave = (atual << 8) | idx[i], cod;
            if (dic.TryGetValue(chave, out cod)) { atual = cod; continue; }
            emitir(atual);
            if (prox < 4096) { dic[chave] = prox++; if (prox > (1 << tam) && tam < 12) tam++; }
            else { emitir(limpar); dic.Clear(); prox = 258; tam = 9; }
            atual = idx[i];
        }
        emitir(atual);
        emitir(fimc);
        if (nbits > 0) saida.Add((byte)acum);
        return saida.ToArray();
    }
}
'@
$quadros = [BarraProgresso]::Quadros($Porcentagem)
[BarraProgresso]::SalvarGif($quadros, [IO.Path]::GetFullPath($Saida), 10)
$quadros | ForEach-Object { $_.Dispose() }
"progresso.gif gerado: ~$Porcentagem%"
