# Spike W5: removes the identity package and the throwaway certificate.
Get-AppxPackage -Name 'Diogenes.Spike' | Remove-AppxPackage
Get-ChildItem 'Cert:\LocalMachine\TrustedPeople', 'Cert:\CurrentUser\My' | Where-Object Subject -eq 'CN=Diogenes Spike' | Remove-Item
"removed"
