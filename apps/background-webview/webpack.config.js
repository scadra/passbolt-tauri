const path = require('path');
const CopyWebpackPlugin = require('copy-webpack-plugin');
const ReplaceInFileWebpackPlugin = require('replace-in-file-webpack-plugin');

module.exports = {
  mode: 'development',
  entry: {
    'background-workspace': './index-workspace.js',
    'background-auth': './index-auth.js',
    'background-import': './index-import.js',
  },
  output: {
    path: path.resolve(__dirname, 'dist'),
    filename: (chunkData) => {
      return `${chunkData.chunk.name}.js`;
    },
  },
  resolve: {
    fallback: {
      "crypto": false,
      "buffer": require.resolve("buffer/"),
      "stream": require.resolve("stream-browserify")
    }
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
      ],
    }),
    new ReplaceInFileWebpackPlugin([{
      dir: 'dist',
      files: ['background-workspace.js', 'background-auth.js', 'background-import.js'],
      rules: [{
          search: '/locales/{{lng}}/{{ns}}.json',
          replace: 'https://background.dist/Background/dist/locales/passbolt-{{lng}}/{{ns}}.json'
      },
      {
        search: '/locales/add/{{lng}}/{{ns}}',
        replace: 'https://background.dist/Background/dist/locales/add/passbolt-{{lng}}/{{ns}}'
      }]
   }]),
  ],
  devtool: 'cheap-module-source-map',
};

