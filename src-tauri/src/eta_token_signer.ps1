$ErrorActionPreference = 'Stop'
try {
    Add-Type -AssemblyName System.Security
    $request = [Console]::In.ReadToEnd() | ConvertFrom-Json
    $fingerprint = $request.fingerprint.ToLowerInvariant()
    $store = [System.Security.Cryptography.X509Certificates.X509Store]::new('My', 'CurrentUser')
    $store.Open('ReadOnly')
    $sha256 = [System.Security.Cryptography.SHA256]::Create()
    $certificate = $null
    foreach ($candidate in $store.Certificates) {
        $digest = [BitConverter]::ToString($sha256.ComputeHash($candidate.RawData)).Replace('-', '').ToLowerInvariant()
        if ($digest -eq $fingerprint -and $candidate.HasPrivateKey) {
            $certificate = $candidate
            break
        }
    }
    if ($null -eq $certificate -or [DateTime]::Now -lt $certificate.NotBefore -or [DateTime]::Now -gt $certificate.NotAfter) { exit 2 }

    $key = [System.Security.Cryptography.X509Certificates.RSACertificateExtensions]::GetRSAPrivateKey($certificate)
    $hardware = $false
    if ($key -is [System.Security.Cryptography.RSACryptoServiceProvider]) {
        $hardware = $key.CspKeyContainerInfo.HardwareDevice -and $key.CspKeyContainerInfo.Removable
    } elseif ($key -is [System.Security.Cryptography.RSACng]) {
        $hardware = $key.Key.Provider.Provider -eq 'Microsoft Smart Card Key Storage Provider'
    }
    if (!$hardware -or $key.KeySize -lt 2048) { exit 2 }
    $key.Dispose()

    # SigningCertificateV2 with SHA-256 (the ESSCertIDv2 default algorithm).
    $oid = [System.Security.Cryptography.Oid]::new('1.2.840.113549.1.9.16.2.47')
    $certHash = $sha256.ComputeHash($certificate.RawData)
    $ess = [byte[]]([byte[]](0x30, 0x26, 0x30, 0x24, 0x30, 0x22, 0x04, 0x20) + $certHash)
    $attribute = [System.Security.Cryptography.CryptographicAttributeObject]::new($oid)
    [void]$attribute.Values.Add([System.Security.Cryptography.AsnEncodedData]::new($oid, $ess))

    $cmsSigner = [System.Security.Cryptography.Pkcs.CmsSigner]::new('IssuerAndSerialNumber', $certificate)
    $cmsSigner.DigestAlgorithm = [System.Security.Cryptography.Oid]::new('2.16.840.1.101.3.4.2.1')
    $cmsSigner.IncludeOption = 'EndCertOnly'
    [void]$cmsSigner.SignedAttributes.Add($attribute)
    $content = [System.Security.Cryptography.Pkcs.ContentInfo]::new([Convert]::FromBase64String($request.canonical))
    $cms = [System.Security.Cryptography.Pkcs.SignedCms]::new($content, $true)
    # The token driver owns any PIN dialog. ORCAA never reads it.
    $cms.ComputeSignature($cmsSigner, $false)
    [Console]::Out.Write([Convert]::ToBase64String($cms.Encode()))
    $store.Close()
} catch {
    exit 3
}
