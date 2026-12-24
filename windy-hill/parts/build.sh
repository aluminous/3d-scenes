cd "$(dirname "$0")"
{ cat 00_head.html; echo '<script>'; echo '{'; echo '"use strict";'; cat 1*.js 2*.js 30_main.js; echo '}'; echo '</script>'; echo '</body>'; echo '</html>'; } > ../index.html
