const path = require('path');
const CopyWebpackPlugin = require('copy-webpack-plugin');
const ReplaceInFileWebpackPlugin = require('replace-in-file-webpack-plugin');

module.exports = {
  mode: 'development',
  entry: {
    'rendered-workspace': './index-workspace.js',
    'rendered-auth': './index-auth.js',
    'rendered-import': './index-import.js',
    'rendered-tray': './index-tray.js',
  },
  output: {
    path: path.resolve(__dirname, 'dist'),
    filename: (chunkData) => {
      return `${chunkData.chunk.name}.js`;
    },
  },
  resolve: {
    alias: {
      'react': path.resolve('./node_modules/react'),
      'react-dom': path.resolve('./node_modules/react-dom'),
      'react-router-dom': path.resolve('./node_modules/react-router-dom'),
      'react-i18next': path.resolve('./node_modules/react-i18next'),
    },
    extensions: ["*", ".js", ".jsx"]
  },
  module: {
    rules: [
      {
        test: /\.(js|jsx)$/,
        exclude: /(node_modules[\\/]((?!(passbolt\-styleguide))))/,
        loader: "babel-loader",
        options: {
          presets: ["@babel/react"],
        },
      },
      {
        test: /\.svg$/,
        use: [          {
          loader: "@svgr/webpack",
          options: {
            svgoConfig: {
              plugins: [
                {
                  name: 'preset-default',
                  params: {
                    overrides: {
                      removeViewBox: false,
                      cleanupIds: false,
                      removeTitle: false,
                      removeDesc: false,
                    },
                  },
                },
                {
                  name: 'prefixIds',
                  params: {
                    prefixIds: false,
                    prefixClassNames: false
                  },
                },
              ],
            }
          }
        }],
      },
    ],
  },
  plugins: [
    new CopyWebpackPlugin({
      patterns: [
        { 
          from: 'node_modules/passbolt-styleguide/src/locales/**/*.json',
          to({ absoluteFilename }) {
            // The source pattern is `.../locales/<locale>/<file>.json`, so the
            // locale is the immediate parent directory name. Using `path` makes
            // the extraction work on POSIX (`/`) and Windows (`\`) without relying
            // on a separator-specific regex.
            const locale = path.basename(path.dirname(absoluteFilename));
            return `locales/passbolt-${locale}/common.json`;
          },
        },        
        { from: 'node_modules/passbolt-styleguide/build/css/themes', to: 'themes'},
        { from: 'node_modules/passbolt-styleguide/src/fonts', to: 'fonts'},
      ]
    }),
    new ReplaceInFileWebpackPlugin([{
      dir: 'dist',
      files: ['rendered-workspace.js', 'rendered-auth.js', 'rendered-import.js', 'rendered-tray.js'],
      // Use regex with /g flag — string `search` only replaces the first
      // occurrence per file (String.prototype.replace semantics). The tray
      // bundle has 113 `/webAccessibleResources/` URLs from the styleguide's
      // ExtQuickAccess routes; without /g only one was rewritten and the
      // mismatch broke route matching for `<Route path={SEARCH_VISIBLE_ROUTES}>`.
      rules: [
        {
          search: /\/webAccessibleResources\//g,
          replace: '/apps/rendered-webview/'
        },
        {
          search: /\/dist\/locales\/\{\{lng\}\}\//g,
          replace: '/apps/rendered-webview/dist/locales/passbolt-{{lng}}/'
        },
      ]
    }]),
  ],
  devtool: "inline-source-map"
};
