-- Add down migration script here
alter table channel drop column required_auth;
alter table channel drop constraint channel_uq1;
