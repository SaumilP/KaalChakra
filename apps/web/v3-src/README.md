# v3 hero bundle

`hero.js` (Three.js, MIT) is bundled to `../assets/v3/hero.js` and committed, so the Vercel build needs no Node step.
Rebuild after editing:

    cd apps/web/v3-src && npm init -y >/dev/null && npm i three@0.187.0 esbuild
    npx esbuild hero.js --bundle --minify --format=iife --target=es2019 --outfile=../assets/v3/hero.js
    rm -rf node_modules package.json package-lock.json

Bundled: three 0.187.0 (MIT, https://github.com/mrdoob/three.js). The hero geometry and shaders are original.
