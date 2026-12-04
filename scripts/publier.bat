@echo off
setlocal

git fetch origin --tags --force
if errorlevel 1 (
  echo Impossible de joindre GitHub.
  exit /b 1
)

set VER=
for /f "tokens=2 delims== " %%v in ('git show origin/main:Cargo.toml ^| findstr /b /c:"version = "') do (
  if not defined VER set VER=%%~v
)
if not defined VER (
  echo Version introuvable dans Cargo.toml.
  exit /b 1
)
set TAG=v%VER%
for /f %%s in ('git rev-parse origin/main') do set SHA=%%s

echo.
echo Version a publier : %TAG%
echo Commit            : %SHA%
echo.

git ls-remote --exit-code --tags origin refs/tags/%TAG% >nul 2>&1
if not errorlevel 1 (
  echo Le tag %TAG% existe deja sur GitHub.
  echo Ne le deplace que si sa publication a echoue ^(croix rouge dans Actions^).
  choice /c ON /m "Le deplacer sur ce commit"
  if errorlevel 2 exit /b 1
  git push origin :refs/tags/%TAG%
  if errorlevel 1 exit /b 1
) else (
  choice /c ON /m "Publier %TAG%"
  if errorlevel 2 exit /b 1
)

git tag -f %TAG% %SHA%
git push origin refs/tags/%TAG%
if errorlevel 1 exit /b 1
echo.
echo Envoye. La publication tourne sur GitHub ^(environ 25 minutes^).
