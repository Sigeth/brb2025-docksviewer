FROM nginx:1.28

COPY ./nginx.conf /etc/nginx/nginx.conf
COPY ./html /var/www/html

RUN rm /var/www/html/flag.txt
